use std::sync::atomic::AtomicBool;

use crate::engine::{
    batch_processor::{BatchProcessOutput, process_files_with_progress},
    error::AppError,
    simplify::simplify,
};

pub use crate::engine::batch_processor::{BatchFileResult, BatchOptimizationResult};

pub fn simplify_files_with_progress<F>(
    paths: &[String],
    output_dir: Option<&str>,
    source_root: Option<&str>,
    output_mode: &str,
    max_size_mb: u64,
    cancellation: &AtomicBool,
    on_progress: F,
) -> Result<BatchOptimizationResult, AppError>
where
    F: FnMut(usize, usize, &BatchFileResult),
{
    process_files_with_progress(
        paths,
        output_dir,
        source_root,
        output_mode,
        max_size_mb,
        cancellation,
        |content, extension| {
            let result = simplify(content, extension)?;

            let saved_bytes = result.saved_bytes.max(0) as u64;

            let saved_percentage = if result.original_size == 0 {
                0.0
            } else {
                saved_bytes as f64 / result.original_size as f64 * 100.0
            };

            Ok(BatchProcessOutput {
                format: extension.to_string(),
                output: result.simplified_code,
                original_size: result.original_size as u64,
                optimized_size: result.simplified_size as u64,
                saved_bytes,
                saved_percentage,
            })
        },
        on_progress,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn run_batch(
        paths: &[String],
        output_dir: Option<&str>,
        source_root: Option<&str>,
        mode: &str,
    ) -> BatchOptimizationResult {
        simplify_files_with_progress(
            paths,
            output_dir,
            source_root,
            mode,
            50,
            &AtomicBool::new(false),
            |_, _, _| {},
        )
        .unwrap()
    }

    #[test]
    fn simplifies_multiple_files() {
        let temp = tempdir().unwrap();
        let output_dir = temp.path().join("output");
        fs::create_dir(&output_dir).unwrap();

        let js = temp.path().join("app.js");
        let ts = temp.path().join("app.ts");
        let jsx = temp.path().join("component.jsx");

        fs::write(
            &js,
                "function check() { let value = true; if (value === true) { return true; } return false; }",
            ).unwrap();
        fs::write(&ts, "let value: boolean = true;").unwrap();
        fs::write(&jsx, "const element = <div>Hello</div>;").unwrap();

        let paths = vec![
            js.to_string_lossy().into_owned(),
            ts.to_string_lossy().into_owned(),
            jsx.to_string_lossy().into_owned(),
        ];

        let result = run_batch(
            &paths,
            Some(output_dir.to_str().unwrap()),
            None,
            "directory",
        );

        assert_eq!(result.total_files, 3);
        assert_eq!(result.succeeded, 3);
        assert_eq!(result.failed, 0);
        assert!(output_dir.join("app.js").is_file());
        assert!(output_dir.join("app.ts").is_file());
        assert!(output_dir.join("component.jsx").is_file());
    }

    #[test]
    fn isolates_invalid_file_without_stopping_batch() {
        let temp = tempdir().unwrap();
        let output_dir = temp.path().join("output");
        fs::create_dir(&output_dir).unwrap();

        let valid = temp.path().join("valid.js");
        let invalid = temp.path().join("invalid.js");

        fs::write(&valid, "const value = true;").unwrap();
        fs::write(&invalid, "function { invalid javascript").unwrap();

        let paths = vec![
            valid.to_string_lossy().into_owned(),
            invalid.to_string_lossy().into_owned(),
        ];

        let result = run_batch(
            &paths,
            Some(output_dir.to_str().unwrap()),
            None,
            "directory",
        );

        assert_eq!(result.total_files, 2);
        assert_eq!(result.succeeded, 1);
        assert_eq!(result.failed, 1);
        assert!(output_dir.join("valid.js").is_file());
        assert!(!output_dir.join("invalid.js").exists());
    }

    #[test]
    fn isolates_unsupported_file_without_stopping_batch() {
        let temp = tempdir().unwrap();
        let output_dir = temp.path().join("output");
        fs::create_dir(&output_dir).unwrap();

        let valid = temp.path().join("valid.js");
        let unsupported = temp.path().join("document.vue");

        fs::write(&valid, "const value = true;").unwrap();
        fs::write(&unsupported, "<template><div>Hello</div></template>").unwrap();

        let paths = vec![
            valid.to_string_lossy().into_owned(),
            unsupported.to_string_lossy().into_owned(),
        ];

        let result = run_batch(
            &paths,
            Some(output_dir.to_str().unwrap()),
            None,
            "directory",
        );

        assert_eq!(result.total_files, 2);
        assert_eq!(result.succeeded, 1);
        assert_eq!(result.failed, 1);
        assert!(output_dir.join("valid.js").is_file());
        assert!(!output_dir.join("document.vue").exists());
    }

    #[test]
    fn preserves_nested_folder_structure() {
        let temp = tempdir().unwrap();
        let source_dir = temp.path().join("source");
        let output_dir = temp.path().join("output");
        let nested = source_dir.join("components");

        fs::create_dir_all(&nested).unwrap();
        fs::create_dir(&output_dir).unwrap();

        let source = nested.join("Button.tsx");
        fs::write(&source, "const Button = () => <button>Hello</button>;").unwrap();

        let result = run_batch(
            &[source.to_string_lossy().into_owned()],
            Some(output_dir.to_str().unwrap()),
            Some(source_dir.to_str().unwrap()),
            "preserve_structure",
        );

        assert_eq!(result.succeeded, 1);
        assert!(output_dir.join("components/Button.tsx").is_file());
    }

    #[test]
    fn overwrites_source_only_in_explicit_mode() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("app.js");

        fs::write(
            &source,
            "let value = true; if (value === true) { console.log(value); }",
        )
        .unwrap();

        let original = fs::read_to_string(&source).unwrap();

        let result = run_batch(
            &[source.to_string_lossy().into_owned()],
            None,
            None,
            "overwrite_source",
        );

        assert_eq!(result.succeeded, 1);

        let expected_path = source.canonicalize().unwrap();

        assert_eq!(
            result.results[0].output_path.as_deref(),
            Some(expected_path.to_str().unwrap())
        );

        let simplified = fs::read_to_string(&source).unwrap();
        assert_ne!(simplified, original);
    }

    #[test]
    fn reports_progress_for_each_file() {
        let temp = tempdir().unwrap();

        let first = temp.path().join("first.js");
        let second = temp.path().join("second.js");

        fs::write(&first, "const first = true;").unwrap();
        fs::write(&second, "const second = false;").unwrap();

        let paths = vec![
            first.to_string_lossy().into_owned(),
            second.to_string_lossy().into_owned(),
        ];

        let mut progress = Vec::new();

        let result = simplify_files_with_progress(
            &paths,
            None,
            None,
            "overwrite_source",
            50,
            &AtomicBool::new(false),
            |completed, total, item| {
                progress.push((completed, total, item.status.clone()));
            },
        )
        .unwrap();

        assert_eq!(result.succeeded, 2);
        assert_eq!(progress.len(), 2);
        assert_eq!(progress[0].0, 1);
        assert_eq!(progress[1].0, 2);
        assert_eq!(progress[0].1, 2);
        assert_eq!(progress[1].1, 2);
    }
}
