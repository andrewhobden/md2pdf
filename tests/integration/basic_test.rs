use std::process::Command;
use std::path::Path;

#[test]
fn test_basic_conversion() {
    // Create a temporary test file
    let test_md = "tests/fixtures/test.md";
    let output_pdf = "/tmp/test_output.pdf";

    // Ensure the test file exists
    assert!(Path::new("examples/sample.md").exists(), "Sample markdown file should exist");

    // Run the converter
    let output = Command::new("cargo")
        .args(&["run", "--", "examples/sample.md", "-o", output_pdf])
        .output()
        .expect("Failed to execute command");

    // Check it succeeded
    assert!(output.status.success(), "Command should succeed");

    // Check output file was created
    assert!(Path::new(output_pdf).exists(), "Output PDF should be created");

    // Cleanup
    std::fs::remove_file(output_pdf).ok();
}

#[test]
fn test_verbose_mode() {
    let output_pdf = "/tmp/test_verbose.pdf";

    let output = Command::new("cargo")
        .args(&["run", "--", "examples/sample.md", "-o", output_pdf, "--verbose"])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Converting") || stdout.contains("Parsing"));

    // Cleanup
    std::fs::remove_file(output_pdf).ok();
}
