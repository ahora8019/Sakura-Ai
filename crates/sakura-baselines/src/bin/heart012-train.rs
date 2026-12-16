use std::path::PathBuf;

fn main() {
    if run().is_err() {
        eprintln!(
            "heart012-train failed; corpus contents and sensitive input details are suppressed"
        );
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut corpus_root: Option<PathBuf> = None;
    let mut source_manifest: Option<PathBuf> = None;
    let mut output_dir: Option<PathBuf> = None;
    let mut arguments = std::env::args_os().skip(1);

    while let Some(argument) = arguments.next() {
        let value = arguments
            .next()
            .ok_or("missing command-line option value")?;
        match argument.to_str() {
            Some("--corpus-root") if corpus_root.is_none() => {
                corpus_root = Some(PathBuf::from(value));
            }
            Some("--source-manifest") if source_manifest.is_none() => {
                source_manifest = Some(PathBuf::from(value));
            }
            Some("--output-dir") if output_dir.is_none() => {
                output_dir = Some(PathBuf::from(value));
            }
            _ => return Err("invalid or duplicate command-line option".into()),
        }
    }

    let corpus_root = corpus_root.ok_or("missing --corpus-root")?;
    let source_manifest = source_manifest.ok_or("missing --source-manifest")?;
    let output_dir = output_dir.ok_or("missing --output-dir")?;
    sakura_baselines::training::run_training(corpus_root, source_manifest, output_dir)
}
