use std::sync::atomic::AtomicBool;

use crate::engine::{
    batch_processor::{BatchProcessOutput, process_files_with_progress},
    error::AppError,
    optimizer::optimize,
};

pub use crate::engine::batch_processor::{BatchFileResult, BatchOptimizationResult};

pub fn optimize_files_with_progress<F>(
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
            let result = optimize(content, extension)?;

            Ok(BatchProcessOutput {
                format: result.format,
                output: result.output,
                original_size: result.original_size,
                optimized_size: result.optimized_size,
                saved_bytes: result.saved_bytes,
                saved_percentage: result.saved_percentage,
            })
        },
        on_progress,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::batch_processor::OutputMode;
    use std::fs;
    use tempfile::tempdir;

    fn run_batch(
        paths: &[String],
        output_dir: Option<&str>,
        source_root: Option<&str>,
        mode: &str,
    ) -> BatchOptimizationResult {
        optimize_files_with_progress(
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
    fn writes_optimized_file_to_output_directory() {
        let temp = tempdir().unwrap();

        let source_dir = temp.path().join("source");
        let output_dir = temp.path().join("output");

        fs::create_dir(&source_dir).unwrap();
        fs::create_dir(&output_dir).unwrap();

        let source = source_dir.join("app.js");
        fs::write(&source, "const value = 1;").unwrap();

        let result = run_batch(
            &[source.to_string_lossy().into_owned()],
            Some(output_dir.to_str().unwrap()),
            None,
            "directory",
        );

        assert_eq!(result.succeeded, 1);
        assert!(output_dir.join("app.js").is_file());
        assert_eq!(fs::read_to_string(&source).unwrap(), "const value = 1;");
    }

    #[test]
    fn preserves_nested_folder_structure() {
        let temp = tempdir().unwrap();

        let source_dir = temp.path().join("source");
        let output_dir = temp.path().join("output");
        let nested = source_dir.join("components");

        fs::create_dir_all(&nested).unwrap();
        fs::create_dir(&output_dir).unwrap();

        let source = nested.join("Button.vue");
        fs::write(&source, "<template>\n  <button>Hello</button>\n</template>").unwrap();

        let result = run_batch(
            &[source.to_string_lossy().into_owned()],
            Some(output_dir.to_str().unwrap()),
            Some(source_dir.to_str().unwrap()),
            "preserve_structure",
        );

        assert_eq!(result.succeeded, 1);
        assert!(output_dir.join("components/Button.vue").is_file());
    }

    #[test]
    fn overwrites_source_only_in_explicit_mode() {
        let temp = tempdir().unwrap();

        let source = temp.path().join("app.js");
        fs::write(&source, "const value = 1;").unwrap();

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

        let optimized = fs::read_to_string(&source).unwrap();
        assert_ne!(optimized, original);
    }

    #[test]
    fn rejects_unknown_output_mode() {
        let result = OutputMode::parse("unknown");

        assert!(result.is_err());
    }
}
