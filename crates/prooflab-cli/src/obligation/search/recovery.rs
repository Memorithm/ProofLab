//! One interrupted verifier, same trusted store, boot and delegated subtree.
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::super::Record;
use super::{
    Claim, ConjectureCandidate, SearchArgs, SearchReport, Trial, check_context, err_string, hex32,
    persist, plan_digest, prepare, read_bounded, restore_prefix, sha256_bytes,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Journal {
    plan: String,
    prefix: Vec<Trial>,
    prepared: Record,
    pid: u32,
    root: PathBuf,
    boot: String,
}

#[derive(Clone, Debug, Serialize)]
pub(super) struct Interruption {
    attempt: String,
    script: String,
    journal_sha256: String,
}

fn root() -> Result<PathBuf, String> {
    super::super::runtime::location("PROOFLAB_CGROUP_ROOT").map_err(|e| e.1)
}

fn boot() -> Result<String, String> {
    fs::read_to_string("/proc/sys/kernel/random/boot_id").map_err(err_string)
}

pub(super) fn arm(
    args: &SearchArgs,
    report: &SearchReport,
    prepared: &Record,
) -> Result<(), String> {
    let entry = json!({
        "plan": plan_digest(args)?, "prefix": report.attempts, "prepared": prepared,
        "pid": std::process::id(), "root": root()?, "boot": boot()?
    });
    let bytes = serde_json::to_vec(&entry).map_err(err_string)?;
    let digest = hex32(&sha256_bytes(&bytes));
    persist(&args.store.join(format!("journal-{digest}.json")), &bytes)?;
    eprintln!("PL34_JOURNAL {} {digest}", prepared.attempt);
    Ok(())
}

fn inspect(args: &SearchArgs, entry: &Journal) -> Result<(), String> {
    let index = entry.prefix.len();
    let attempt = format!("try-{}", index + 1);
    let attempts = args.store.join("attempts");
    let dir = attempts.join(&attempt);
    if index >= usize::from(args.max_attempts)
        || entry.plan != plan_digest(args)?
        || entry.prepared.attempt != attempt
        || entry.prepared.verdict != "incomplete"
        || entry.prepared.kernel.is_some()
        || entry.prepared.parent_receipt.is_some()
        || entry.boot != boot()?
        || entry.root != root()?
    {
        return Err("unrelated journal or environment".into());
    }
    for name in ["result.json", "artifacts", "recovered.json"] {
        if args.store.join(name).try_exists().map_err(err_string)? {
            return Err("store already finalized or recovered".into());
        }
    }
    if fs::read_dir(attempts).map_err(err_string)?.count() != index + 1
        || !dir.symlink_metadata().map_err(err_string)?.is_dir()
        || fs::read_dir(dir).map_err(err_string)?.next().is_some()
    {
        return Err("ambiguous attempt state".into());
    }
    // Require a surviving, empty cgroup. Never signal an old PID.
    let prefix = format!("prooflab-{}-", entry.pid);
    let mut found = false;
    for item in fs::read_dir(&entry.root).map_err(err_string)? {
        let group = item.map_err(err_string)?;
        if group.file_name().to_string_lossy().starts_with(&prefix) {
            let path = group.path().join("cgroup.events");
            let events = fs::read_to_string(path).map_err(err_string)?;
            if !events.lines().any(|line| line == "populated 0") {
                return Err("interrupted verifier still active".into());
            }
            found = true;
        }
    }
    if !found {
        return Err("missing verifier cgroup".into());
    }
    Ok(())
}

pub(super) fn restore(
    args: &SearchArgs,
    digest: &str,
    claim: &Claim,
    candidate: &ConjectureCandidate,
    queue: &[String; 3],
    report: &mut SearchReport,
) -> Result<(), String> {
    if digest.len() != 64 || !digest.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("expected journal SHA-256".into());
    }
    let path = args.store.join(format!("journal-{digest}.json"));
    let bytes = read_bounded(&path, 1 << 20)?;
    if hex32(&sha256_bytes(&bytes)) != digest {
        return Err("altered recovery journal".into());
    }
    let entry: Journal = serde_json::from_slice(&bytes).map_err(err_string)?;
    inspect(args, &entry)?;
    let script = &queue[entry.prefix.len()];
    let input = prepare(claim, candidate, script, &args.revision)?;
    check_context(&entry.prepared, &input)?;
    let stage = PathBuf::from(format!(".prooflab-obligation-{}.lean", entry.pid));
    if read_bounded(&stage, 4096)? != input.source.as_bytes() {
        return Err("staged source mismatch".into());
    }
    restore_prefix(args, entry.prefix, claim, candidate, queue, report)?;
    let interrupted = Interruption {
        attempt: entry.prepared.attempt,
        script: script.clone(),
        journal_sha256: digest.into(),
    };
    let marker = serde_json::to_vec(&interrupted).map_err(err_string)?;
    persist(&args.store.join("recovered.json"), &marker)?;
    report.interrupted = Some(interrupted);
    report.remaining -= 1;
    Ok(())
}
