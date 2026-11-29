//! End-to-end regression against FlashProve's published, full-dimension synthetic example.

use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
#[ignore = "requires the pinned FlashProve submodule and several GiB of RAM; run in release mode"]
fn verifies_upstream_full_size_proof() {
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../upstream/FlashProve/examples/full-size");
    let id = fs::read_to_string(fixture.join("ID.txt"))
        .expect("run git submodule update --init upstream/FlashProve first");
    let id = id.trim();
    let output = Command::new(env!("CARGO_BIN_EXE_fp-host"))
        .arg(fixture.join("config"))
        .arg(fixture.join("ivk"))
        .arg(fixture.join("example.req"))
        .arg(fixture.join("example.y"))
        .arg(fixture.join("example.proof"))
        .args(["-id", id, "-q"])
        .output()
        .expect("run fp-host");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.lines().last() == Some("YES"),
        "expected full-size proof acceptance, got {}\n{}\n{}",
        output.status,
        stdout,
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout.lines().any(|line| {
            line.starts_with(&format!("result-v1 status=0 claim=exact-match id={id} "))
                && line.contains("tokens=24..1023 ")
                && line.contains("stages=key,leaf,request ")
        }),
        "{stdout}"
    );
}
