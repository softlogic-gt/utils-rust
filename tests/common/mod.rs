use std::path::PathBuf;

/// The `output` that `parity/run.sh` recorded from the PHP package for this case.
#[allow(dead_code)]
pub fn fixture(case: &str) -> serde_json::Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("parity/fixtures/{case}.json"));
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("missing fixture {}: {error}. Run parity/run.sh", path.display()));
    let mut fixture: serde_json::Value = serde_json::from_str(&text).expect("fixture is valid JSON");

    fixture["output"].take()
}
