//! Taskwarrior CLI backend: live tasks via the `task` subprocess.
//! Overview: `docs/backend.md`. Commands inherit the environment, so
//! `TASKDATA`/`TASKRC` overrides keep tests off live data.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How long a background `task sync` may run before it is killed. A hung
/// sync server must not block, strand the UI's sync slot, or leak the child.
pub const SYNC_TIMEOUT: Duration = Duration::from_secs(30);

/// Poll cadence while waiting on a timed subprocess (worker thread only).
const TIMEOUT_POLL_INTERVAL: Duration = Duration::from_millis(10);

/// Resolve the task data directory without touching the environment.
///
/// `taskdata` is the `TASKDATA` override when present; otherwise fall back
/// to the conventional `~/.task` location.
pub fn resolve_data_dir(taskdata: Option<String>) -> PathBuf {
    match taskdata {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => {
            let home = std::env::var("HOME").unwrap_or_else(|_| String::from("~"));
            PathBuf::from(home).join(".task")
        }
    }
}

/// Current task data directory honoring `TASKDATA`.
pub fn data_dir() -> PathBuf {
    resolve_data_dir(std::env::var("TASKDATA").ok())
}

fn task_command(args: &[&str]) -> Command {
    let mut cmd = Command::new("task");
    cmd.args(args);
    cmd
}

/// Run a `task` write command: `Ok(stdout)` on success, `Err(stderr)` on
/// failure (stdout/status when stderr is empty, so failures always explain
/// themselves). Per-command `TASKDATA`/`TASKRC` overrides isolate tests.
pub fn run_write_with_env(
    args: &[&str],
    taskdata: Option<&Path>,
    taskrc: Option<&Path>,
) -> Result<String, String> {
    let mut cmd = task_command(args);
    if let Some(dir) = taskdata {
        cmd.env("TASKDATA", dir);
    }
    if let Some(rc) = taskrc {
        cmd.env("TASKRC", rc);
    }
    let output = cmd.output().map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    if output.status.success() {
        Ok(stdout)
    } else if !stderr.trim().is_empty() {
        Err(stderr.trim().to_string())
    } else if !stdout.trim().is_empty() {
        Err(stdout.trim().to_string())
    } else {
        Err(format!("task {} failed: {}", args.join(" "), output.status))
    }
}

pub fn run_write(args: &[&str]) -> Result<String, String> {
    run_write_with_env(args, None, None)
}

/// Like [`run_write_with_env`], but kills and reaps the child after
/// `timeout` instead of waiting forever. Intended for `task sync`, whose
/// server can hang; the timeout error names the operation so toasts read
/// `sync timed out after 30s`.
pub fn run_write_with_env_timeout(
    args: &[&str],
    taskdata: Option<&Path>,
    taskrc: Option<&Path>,
    timeout: Duration,
) -> Result<String, String> {
    let mut cmd = task_command(args);
    if let Some(dir) = taskdata {
        cmd.env("TASKDATA", dir);
    }
    if let Some(rc) = taskrc {
        cmd.env("TASKRC", rc);
    }
    let label = args.first().copied().unwrap_or("task");
    let failure_prefix = format!("task {}", args.join(" "));
    run_timed_command(cmd, label, &failure_prefix, timeout)
}

/// Run `cmd` (stdout/stderr piped, stdin null), polling `try_wait` until
/// `timeout`: on expiry the child is killed and waited on, so it is never
/// leaked or left a zombie. Pipes drain on helper threads so a chatty or
/// hung child cannot block on a full pipe buffer.
fn run_timed_command(
    mut cmd: Command,
    label: &str,
    failure_prefix: &str,
    timeout: Duration,
) -> Result<String, String> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| e.to_string())?;
    // Drain both pipes on helper threads: a chatty child could otherwise
    // block on a full pipe buffer and be mistaken for a hang. Piping via
    // `wait_with_output` is impossible while polling `try_wait`, so read
    // what was buffered before the kill/exit; sync output here is tiny,
    // and the exit-branch below simply collects the remaining output.
    let mut stdout_pipe = child.stdout.take();
    let mut stderr_pipe = child.stderr.take();
    let (out_tx, out_rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(p) = &mut stdout_pipe {
            let _ = p.read_to_end(&mut buf);
        }
        let _ = out_tx.send(buf);
    });
    let (err_tx, err_rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(p) = &mut stderr_pipe {
            let _ = p.read_to_end(&mut buf);
        }
        let _ = err_tx.send(buf);
    });
    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if Instant::now() >= deadline {
                    // Reap the child: kill, then wait, so no zombie or
                    // leaked process outlives the timeout.
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("{label} timed out after {}s", timeout.as_secs()));
                }
                std::thread::sleep(TIMEOUT_POLL_INTERVAL);
            }
            Err(e) => return Err(e.to_string()),
        }
    };
    let stdout = out_rx
        .recv()
        .map(|b| String::from_utf8_lossy(&b).to_string())
        .unwrap_or_default();
    let stderr = err_rx
        .recv()
        .map(|b| String::from_utf8_lossy(&b).to_string())
        .unwrap_or_default();
    if status.success() {
        Ok(stdout)
    } else if !stderr.trim().is_empty() {
        Err(stderr.trim().to_string())
    } else if !stdout.trim().is_empty() {
        Err(stdout.trim().to_string())
    } else {
        Err(format!("{failure_prefix} failed: {status}"))
    }
}

/// Open rows: OR the three open statuses. `+PENDING` alone misses future
/// `wait:` tasks, and `status.any:pending,active,waiting` is a taskwarrior
/// 3.6 wildcard that matches every task (including completed/deleted), so
/// neither works. Boolean `or` filters in the command's arg tokens keep this
/// export bounded to open tasks.
pub fn pending_args() -> Vec<String> {
    vec![
        "status:pending".into(),
        "or".into(),
        "status:active".into(),
        "or".into(),
        "status:waiting".into(),
        "export".into(),
    ]
}

/// Bounded completed tail: a custom report sorted by `end` descending, with
/// `limit:10` parsed before `export` so taskwarrior sorts then limits. The
/// report needs `columns` to be recognized; `export <report>` still emits full
/// task JSON (including `depends`). Callers still sort/truncate defensively.
pub fn completed_args() -> Vec<String> {
    vec![
        "+COMPLETED".into(),
        "rc.report.siap_completed.sort=end-".into(),
        "rc.report.siap_completed.columns=id".into(),
        "limit:10".into(),
        "export".into(),
        "siap_completed".into(),
    ]
}

pub fn sync_args() -> Vec<String> {
    vec!["sync".into()]
}

/// Export open tasks as JSON. `+PENDING` alone would miss `waiting`
/// tasks, so the filter names every open status. `deleted` never fetched.
pub fn export_pending() -> Result<String, String> {
    let args = pending_args();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    run_write(&refs)
}

/// Export the latest 10 completed tasks (`+COMPLETED`, report-sorted by
/// `end` desc) as JSON for the capped tail.
pub fn export_completed() -> Result<String, String> {
    let args = completed_args();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    run_write(&refs)
}

pub fn section_uda_args() -> Vec<String> {
    vec![
        "rc.confirmation=off".to_string(),
        "config".to_string(),
        "uda.siapsection.type".to_string(),
        "string".to_string(),
    ]
}

/// Register the section UDA as a string type, non-interactively (launch must
/// never wait on a prompt). The name is `siapsection` (no dot): taskwarrior 3.5
/// treats dotted `siap.section` as description text; reads still accept the
/// dotted keys as fixtures.
pub fn ensure_section_uda() -> Result<String, String> {
    let args = section_uda_args();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    run_write(&refs)
}

/// True when a recur draft means "no recurrence" (empty, `none`,
/// or the explicit clear row). Shared by add and popup saves.
pub fn is_recur_cleared(recur: &str) -> bool {
    let r = recur.trim();
    r.is_empty() || r.eq_ignore_ascii_case("none") || r.eq_ignore_ascii_case("no recurrence")
}

/// `task add` args from quick-add fields: empty project/due skipped, priority
/// skipped when `None`, one `+tag` per tag, `siapsection:` stamped when the
/// draft carries a section, `depends:u1,u2` as one attribute, `recur:` skipped
/// when cleared.
#[allow(clippy::too_many_arguments)] // add fields travel together; grouping adds noise.
pub fn build_add_args(
    desc: &str,
    project: &str,
    due: &str,
    prio: Option<char>,
    tags: &[String],
    depends: &[String],
    recur: &str,
    section: &str,
) -> Vec<String> {
    let mut args = vec!["add".to_string(), desc.to_string()];
    if !project.trim().is_empty() {
        args.push(format!("project:{}", project.trim()));
    }
    if !due.trim().is_empty() {
        args.push(format!("due:{}", due.trim()));
    }
    if let Some(p) = prio {
        let v = match p {
            'H' => "H",
            'M' => "M",
            _ => "L",
        };
        args.push(format!("priority:{v}"));
    }
    for t in tags {
        let tag = t.trim();
        if !tag.is_empty() {
            args.push(format!("+{tag}"));
        }
    }
    let deps: Vec<String> = depends
        .iter()
        .map(|d| d.trim().to_string())
        .filter(|d| !d.is_empty())
        .collect();
    if !deps.is_empty() {
        args.push(format!("depends:{}", deps.join(",")));
    }
    if !is_recur_cleared(recur) {
        args.push(format!("recur:{}", recur.trim()));
    }
    if !section.trim().is_empty() {
        args.push(format!("siapsection:{}", section.trim()));
    }
    args
}

/// `task <uuid> modify` args from popup fields: always sets description/project/
/// due/priority/recur/section so clears persist; tags diffed (`+added`/`-removed`).
#[allow(clippy::too_many_arguments)] // popup fields travel together; grouping adds noise.
pub fn build_modify_args(
    uuid: &str,
    desc: &str,
    project: &str,
    due: &str,
    prio: char,
    old_tags: &[String],
    new_tags: &[String],
    section: &str,
    recur: &str,
) -> Vec<String> {
    let mut args = vec![uuid.to_string(), "modify".to_string()];
    args.push(format!("description:{desc}"));
    // Empty project/due clears the field (`project:`/`due:`).
    args.push(format!("project:{}", project.trim()));
    let due_arg = due.trim();
    if due_arg.is_empty() || due_arg == "—" {
        args.push("due:".to_string());
    } else {
        args.push(format!("due:{due_arg}"));
    }
    let prio_v = match prio {
        'H' => "H",
        'M' => "M",
        _ => "L",
    };
    args.push(format!("priority:{prio_v}"));
    // Empty/`none` clears the field (`recur:`); otherwise set it.
    if is_recur_cleared(recur) {
        args.push("recur:".to_string());
    } else {
        args.push(format!("recur:{}", recur.trim()));
    }
    let old: std::collections::HashSet<&str> = old_tags
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    let new: std::collections::HashSet<&str> = new_tags
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    for tag in new.difference(&old) {
        args.push(format!("+{tag}"));
    }
    for tag in old.difference(&new) {
        args.push(format!("-{tag}"));
    }
    if !section.trim().is_empty() {
        args.push(format!("siapsection:{}", section.trim()));
    }
    args
}

pub fn build_start_args(uuid: &str) -> Vec<String> {
    vec![uuid.to_string(), "start".to_string()]
}

pub fn build_stop_args(uuid: &str) -> Vec<String> {
    vec![uuid.to_string(), "stop".to_string()]
}

pub fn build_done_args(uuid: &str) -> Vec<String> {
    vec![uuid.to_string(), "done".to_string()]
}

pub fn build_undone_args(uuid: &str) -> Vec<String> {
    vec![
        uuid.to_string(),
        "modify".to_string(),
        "status:pending".to_string(),
    ]
}

pub fn build_undo_args() -> Vec<String> {
    vec!["rc.confirmation=no".to_string(), "undo".to_string()]
}

/// The UI confirms via its own `y/n` modal, so the subprocess must never
/// prompt (it has no stdin under `output()`).
pub fn build_delete_args(uuid: &str) -> Vec<String> {
    vec![
        "rc.confirmation=no".to_string(),
        uuid.to_string(),
        "delete".to_string(),
    ]
}

/// Delete a recurring template or one occurrence without cascading.
/// `recurrence.confirmation=no` answers taskwarrior's "delete all pending
/// recurrences?" prompt; the caller deletes the rest explicitly.
pub fn build_recur_delete_args(uuid: &str) -> Vec<String> {
    vec![
        "rc.confirmation=no".to_string(),
        "rc.recurrence.confirmation=no".to_string(),
        uuid.to_string(),
        "delete".to_string(),
    ]
}

/// Args removing `recur` and `parent` from one generated occurrence while
/// keeping every other attribute. Taskwarrior refuses `modify recur:` on a
/// recurring task, but its `edit` path accepts the same change, so a
/// non-interactive `sed` editor strips the two fields from the edit file.
pub fn build_detach_recur_args(uuid: &str) -> Vec<String> {
    vec![
        "rc.verbose=nothing".to_string(),
        "rc.editor=sed -i.bak -e '/^[[:space:]]*Recur:/d' -e '/^[[:space:]]*Parent:/d'".to_string(),
        uuid.to_string(),
        "edit".to_string(),
    ]
}

pub fn build_section_args(uuid: &str, section: &str) -> Vec<String> {
    vec![
        uuid.to_string(),
        "modify".to_string(),
        format!("siapsection:{}", section.trim()),
    ]
}

pub fn build_tag_args(uuid: &str, add: &[String], remove: &[String]) -> Vec<String> {
    let mut args = vec![uuid.to_string(), "modify".to_string()];
    for tag in add {
        let tag = tag.trim();
        if !tag.is_empty() {
            args.push(format!("+{tag}"));
        }
    }
    for tag in remove {
        let tag = tag.trim();
        if !tag.is_empty() {
            args.push(format!("-{tag}"));
        }
    }
    args
}

/// Native blocking (`task <task> modify depends:<dep>`), add-if-missing so
/// other dependencies stay untouched.
pub fn build_depends_add_args(task_uuid: &str, dep_uuid: &str) -> Vec<String> {
    vec![
        task_uuid.to_string(),
        "modify".to_string(),
        format!("depends:{dep_uuid}"),
    ]
}

pub fn build_annotate_args(uuid: &str, text: &str) -> Vec<String> {
    vec![uuid.to_string(), "annotate".to_string(), text.to_string()]
}

/// Taskwarrior matches the annotation by its exact description text.
pub fn build_denotate_args(uuid: &str, text: &str) -> Vec<String> {
    vec![uuid.to_string(), "denotate".to_string(), text.to_string()]
}

/// Remove one link only (`task <task> modify depends:-<dep>`).
pub fn build_depends_remove_args(task_uuid: &str, dep_uuid: &str) -> Vec<String> {
    vec![
        task_uuid.to_string(),
        "modify".to_string(),
        format!("depends:-{dep_uuid}"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timed_command_kills_hung_child() {
        // Mechanic: a child that overruns `timeout` is killed and reaped,
        // returning promptly instead of blocking forever.
        let start = Instant::now();
        let result = run_timed_command(
            {
                let mut cmd = Command::new("sleep");
                cmd.arg("30");
                cmd
            },
            "sync",
            "task sync",
            Duration::from_millis(150),
        );
        assert_eq!(result, Err("sync timed out after 0s".to_string()));
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "timeout returns promptly, not after the child's 30s sleep: {:?}",
            start.elapsed()
        );
    }
}
