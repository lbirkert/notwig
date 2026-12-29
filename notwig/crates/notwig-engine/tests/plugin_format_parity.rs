//! Cross-format parity scan for installed plugins.
//!
//! Run through `../effekt/scripts/test-plugin-parity.sh`. The harness scans the
//! platform's installed plugin locations, groups descriptors that describe the
//! same plugin, then checks each group across the formats that are installed:
//!
//! - native editor window size and content (PNG captures),
//! - matched parameters randomized with one deterministic sequence,
//! - a generated stereo audio clip rendered through each format,
//! - rendered audio aligned by each format's reported latency.
//!
//! The harness intentionally runs on the process main thread because native
//! editor windows require it. It writes a JSON report, prints a compact list
//! of failed plugins with their reasons, and keeps PNG/WAV artifacts for failed
//! groups by default. On macOS editor windows open in background mode so they
//! do not activate the app, steal focus, or intercept mouse events.
//!
//! `cargo test --workspace` invokes this target without plugin features; in
//! that case it prints a skip notice and exits successfully. The script sets
//! `NOTWIG_PLUGIN_PARITY=1` and enables the available format features.

#[cfg(all(
    any(target_os = "macos", target_os = "linux", target_os = "windows"),
    any(
        feature = "vst3",
        feature = "vst2",
        feature = "clap",
        feature = "lv2",
        feature = "au",
        feature = "au3"
    )
))]
fn main() {
    desktop::main();
}

#[cfg(not(all(
    any(target_os = "macos", target_os = "linux", target_os = "windows"),
    any(
        feature = "vst3",
        feature = "vst2",
        feature = "clap",
        feature = "lv2",
        feature = "au",
        feature = "au3"
    )
)))]
fn main() {
    eprintln!(
        "plugin format parity requires a desktop OS and at least one plugin format feature; skipping"
    );
}

#[cfg(all(
    any(target_os = "macos", target_os = "linux", target_os = "windows"),
    any(
        feature = "vst3",
        feature = "vst2",
        feature = "clap",
        feature = "lv2",
        feature = "au",
        feature = "au3"
    )
))]
mod desktop {
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    use notwig_core::dsp::{ParamSpec, ProcessContext, ProcessStatus, RenderConfig, TransportInfo};
    use notwig_core::{Norm01, ParamValue};
    use notwig_engine::plugins::{
        NativePluginWindow, PluginCapabilities, PluginDescriptor, PluginFormat, PluginHost,
        PluginInstance, WindowHost,
    };
    use serde::{Deserialize, Serialize};

    const DEFAULT_SEED: u64 = 0x4e6f_7477_6967_0001;

    pub fn main() {
        if std::env::var_os("NOTWIG_PLUGIN_PARITY").is_none() {
            eprintln!(
                "skipping plugin format parity; run ../effekt/scripts/test-plugin-parity.sh or set NOTWIG_PLUGIN_PARITY=1"
            );
            return;
        }
        let options = match Options::parse(std::env::args().skip(1)) {
            Ok(options) => options,
            Err(error) => {
                eprintln!("plugin format parity: {error}");
                eprintln!("{}", Options::HELP);
                std::process::exit(2);
            }
        };
        if let (Some(group_path), Some(report_path)) =
            (&options.worker_group, &options.worker_report)
        {
            run_worker(&options, group_path, report_path);
            return;
        }
        match run(&options) {
            Ok(summary) => {
                eprintln!(
                    "plugin format parity: {} groups, {} passed, {} failed, {} errored, {} skipped; report {}",
                    summary.groups,
                    summary.passed,
                    summary.failed,
                    summary.errors,
                    summary.skipped,
                    options.report.display()
                );
                if !summary.failures.is_empty() {
                    eprintln!("failed plugins:");
                    for failure in &summary.failures {
                        eprintln!("  - {failure}");
                    }
                }
                if summary.groups == 0 {
                    std::process::exit(2);
                }
                if summary.failed > 0 || summary.errors > 0 {
                    std::process::exit(1);
                }
            }
            Err(error) => {
                eprintln!("plugin format parity failed: {error}");
                std::process::exit(2);
            }
        }
    }

    fn run_worker(options: &Options, group_path: &Path, report_path: &Path) {
        let mut window_host = if options.gui {
            let host_options = notwig_engine::plugins::WindowHostOptions {
                background: cfg!(target_os = "macos"),
                ..notwig_engine::plugins::WindowHostOptions::default()
            };
            match WindowHost::with_options(host_options) {
                Ok(host) => {
                    eprintln!("editor window backend: {:?}", host.backend());
                    Some(host)
                }
                Err(error) => {
                    eprintln!("editor window host unavailable: {error}");
                    None
                }
            }
        } else {
            None
        };
        let group: Group = if let Some(group) = std::fs::read(group_path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        {
            group
        } else {
            eprintln!(
                "plugin format parity worker: could not read group {}",
                group_path.display()
            );
            std::process::exit(2);
        };
        let mut host = PluginHost::new();
        let report = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_group(&mut host, window_host.as_mut(), &group, options)
        })) {
            Ok(report) => report,
            Err(payload) => GroupReport::error(
                &group,
                format!(
                    "plugin group panicked while under test: {}",
                    panic_message(&payload)
                ),
            ),
        };
        match serde_json::to_vec_pretty(&report) {
            Ok(bytes) => {
                if let Err(error) = std::fs::write(report_path, bytes) {
                    eprintln!(
                        "plugin format parity worker: write {}: {error}",
                        report_path.display()
                    );
                    std::process::exit(2);
                }
            }
            Err(error) => {
                eprintln!("plugin format parity worker: serialize report: {error}");
                std::process::exit(2);
            }
        }
    }

    fn run(options: &Options) -> Result<Summary, String> {
        if let Some(parent) = options.report.parent() {
            std::fs::create_dir_all(parent).map_err(|error| {
                format!("create report directory {}: {error}", parent.display())
            })?;
        }
        let mut host = PluginHost::new();
        let descriptors = descriptors_for_run(&mut host, options)?;
        let scanned_descriptors = descriptors.len();
        let groups = build_groups(descriptors, options);
        if groups.is_empty() {
            eprintln!("no plugin groups with at least two installed formats matched the filters");
            let report = Report {
                generated_utc: now_utc(),
                options: options.report_options(),
                scanned_descriptors,
                groups: Vec::new(),
            };
            write_report(&report, &options.report)?;
            return Ok(Summary::default());
        }
        eprintln!("scan found {} candidate plugin group(s)", groups.len());
        let mut report = Report {
            generated_utc: now_utc(),
            options: options.report_options(),
            scanned_descriptors,
            groups: Vec::new(),
        };
        let mut summary = Summary::default();
        run_groups(&groups, options, &mut report, &mut summary)?;
        write_report(&report, &options.report)?;
        Ok(summary)
    }

    fn descriptors_for_run(
        host: &mut PluginHost,
        options: &Options,
    ) -> Result<Vec<PluginDescriptor>, String> {
        let Some(path) = &options.scan_cache else {
            return Ok(host.scan(&[]));
        };
        if !options.refresh_scan_cache && path.exists() {
            host.load_cache(path)
                .map_err(|error| format!("load plugin scan cache {}: {error}", path.display()))?;
            let descriptors = host.cache().descriptors();
            if !descriptors.is_empty() {
                eprintln!(
                    "using cached plugin scan: {} ({} descriptors)",
                    path.display(),
                    descriptors.len()
                );
                return Ok(descriptors);
            }
            eprintln!("plugin scan cache {} is empty; rescanning", path.display());
        }
        let descriptors = host.scan(&[]);
        host.save_cache(path)
            .map_err(|error| format!("save plugin scan cache {}: {error}", path.display()))?;
        eprintln!(
            "wrote plugin scan cache: {} ({} descriptors)",
            path.display(),
            descriptors.len()
        );
        Ok(descriptors)
    }

    fn run_groups(
        groups: &[Group],
        options: &Options,
        report: &mut Report,
        summary: &mut Summary,
    ) -> Result<(), String> {
        let limit = options.max_groups.unwrap_or(groups.len()).min(groups.len());
        if options.jobs <= 1 || limit <= 1 {
            for index in 0..limit {
                let group = &groups[index];
                print_group(index, groups.len(), group);
                let group_report = run_group_isolated(group, options, index);
                record_group(&group_report, summary);
                report.groups.push(group_report);
                write_report(report, &options.report)?;
            }
            return Ok(());
        }

        let jobs = options.jobs.min(limit);
        let next = AtomicUsize::new(0);
        let (sender, receiver) = mpsc::channel();
        let mut write_error = None;
        std::thread::scope(|scope| {
            for _ in 0..jobs {
                let sender = sender.clone();
                let next = &next;
                scope.spawn(move || {
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        if index >= limit {
                            break;
                        }
                        let group = &groups[index];
                        print_group(index, groups.len(), group);
                        let group_report = run_group_isolated(group, options, index);
                        if sender.send((index, group_report)).is_err() {
                            break;
                        }
                    }
                });
            }
            drop(sender);
            let mut completed = BTreeMap::new();
            while let Ok((index, group_report)) = receiver.recv() {
                record_group(&group_report, summary);
                completed.insert(index, group_report);
                report.groups = completed.values().cloned().collect();
                if let Err(error) = write_report(report, &options.report) {
                    write_error = Some(error);
                    break;
                }
            }
        });
        if let Some(error) = write_error {
            return Err(error);
        }
        Ok(())
    }

    fn print_group(index: usize, total: usize, group: &Group) {
        eprintln!(
            "[{}/{}] {} — {}",
            index + 1,
            total,
            group.label(),
            group
                .descriptors
                .iter()
                .map(|descriptor| descriptor.format.prefix())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }

    fn record_group(group_report: &serde_json::Value, summary: &mut Summary) {
        let status = group_report
            .get("status")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("fail");
        match status {
            "pass" => summary.passed += 1,
            "fail" => summary.failed += 1,
            "error" => summary.errors += 1,
            _ => summary.skipped += 1,
        }
        summary.groups += 1;
        let error_count = array_len(group_report, "errors");
        let warning_count = array_len(group_report, "warnings");
        eprintln!("    {status} ({error_count} error(s), {warning_count} warning(s))");
        if matches!(status, "fail" | "error") {
            let name = group_report
                .get("name")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("unknown plugin");
            let vendor = group_report
                .get("vendor")
                .and_then(serde_json::Value::as_str)
                .filter(|vendor| !vendor.is_empty());
            let reasons = failure_reasons(group_report);
            let label = match vendor {
                Some(vendor) => format!("{name} ({vendor})"),
                None => name.to_owned(),
            };
            summary
                .failures
                .push(format!("{label}: {}", reasons.join("; ")));
        }
    }

    fn failure_reasons(report: &serde_json::Value) -> Vec<String> {
        const MAX_REASONS: usize = 4;
        let mut reasons = Vec::new();
        if let Some(errors) = report.get("errors").and_then(serde_json::Value::as_array) {
            for error in errors.iter().filter_map(serde_json::Value::as_str) {
                push_failure_reason(&mut reasons, error);
            }
        }
        if let Some(formats) = report
            .get("audio")
            .and_then(|audio| audio.get("formats"))
            .and_then(serde_json::Value::as_array)
        {
            for format in formats {
                let prefix = format
                    .get("format")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("audio");
                for key in ["errors", "parameter_mismatches"] {
                    if let Some(entries) = format.get(key).and_then(serde_json::Value::as_array) {
                        for entry in entries.iter().filter_map(serde_json::Value::as_str) {
                            push_failure_reason(&mut reasons, &format!("{prefix}: {entry}"));
                        }
                    }
                }
            }
        }
        let omitted = reasons.len().saturating_sub(MAX_REASONS);
        reasons.truncate(MAX_REASONS);
        if omitted > 0 {
            reasons.push(format!("{omitted} more error(s)"));
        }
        if reasons.is_empty() {
            reasons.push("failed without a detailed error".into());
        }
        reasons
    }

    fn push_failure_reason(reasons: &mut Vec<String>, reason: &str) {
        const MAX_CHARS: usize = 240;
        let mut reason: String = reason.chars().take(MAX_CHARS).collect();
        if reason.chars().count() == MAX_CHARS {
            reason.push('…');
        }
        if !reasons.contains(&reason) {
            reasons.push(reason);
        }
    }

    // Each group runs in a fresh child process. Plugin editors are native code
    // and a single bad plugin can panic, segfault, or hang; isolating a group
    // keeps the rest of the scan alive and leaves the report for the failure.
    // If the worker dies while a specific format is active, retry the group
    // without that format so the other formats still produce comparisons.
    fn run_group_isolated(group: &Group, options: &Options, index: usize) -> serde_json::Value {
        let mut remaining = group.clone();
        let mut crashes: Vec<(PluginDescriptor, String)> = Vec::new();
        for attempt in 0..4 {
            let worker_dir = std::env::temp_dir().join(format!(
                "notwig-parity-{}-{index}-{attempt}",
                std::process::id()
            ));
            let outcome = run_group_worker(&remaining, options, &worker_dir);
            let progress = read_progress(&worker_dir.join("progress"));
            let _ = std::fs::remove_dir_all(&worker_dir);
            match outcome {
                WorkerOutcome::Report(report) => {
                    return merge_crashes(report, &crashes);
                }
                WorkerOutcome::Infrastructure(error) => {
                    let report = GroupReport::error(&remaining, error);
                    let value = serde_json::to_value(report).unwrap_or(serde_json::Value::Null);
                    return merge_crashes(value, &crashes);
                }
                WorkerOutcome::Crashed { error, timed_out } => {
                    let Some((phase, type_id)) = progress else {
                        let report = GroupReport::error(&remaining, error);
                        let value = serde_json::to_value(report).unwrap_or(serde_json::Value::Null);
                        return merge_crashes(value, &crashes);
                    };
                    let Some(position) = remaining
                        .descriptors
                        .iter()
                        .position(|descriptor| descriptor.type_id == type_id)
                    else {
                        let report = GroupReport::error(&remaining, error);
                        let value = serde_json::to_value(report).unwrap_or(serde_json::Value::Null);
                        return merge_crashes(value, &crashes);
                    };
                    if remaining.descriptors.len() <= 2 {
                        let report = GroupReport::error(&remaining, error);
                        let value = serde_json::to_value(report).unwrap_or(serde_json::Value::Null);
                        return merge_crashes(value, &crashes);
                    }
                    let descriptor = remaining.descriptors.remove(position);
                    let label = descriptor.format.prefix();
                    let crash = if timed_out {
                        format!("{label}: worker timed out during {phase} ({error})")
                    } else {
                        format!("{label}: worker failed during {phase} ({error})")
                    };
                    crashes.push((descriptor, crash));
                }
            }
        }
        let report = GroupReport::error(
            &remaining,
            "group still failed after excluding each crashing format".into(),
        );
        let value = serde_json::to_value(report).unwrap_or(serde_json::Value::Null);
        merge_crashes(value, &crashes)
    }

    enum WorkerOutcome {
        Report(serde_json::Value),
        Crashed { error: String, timed_out: bool },
        Infrastructure(String),
    }

    fn run_group_worker(group: &Group, options: &Options, worker_dir: &Path) -> WorkerOutcome {
        let group_path = worker_dir.join("group.json");
        let report_path = worker_dir.join("report.json");
        let progress_path = worker_dir.join("progress");
        let result = (|| -> Result<WorkerOutcome, String> {
            std::fs::create_dir_all(worker_dir).map_err(|error| {
                format!("create worker directory {}: {error}", worker_dir.display())
            })?;
            let group_bytes =
                serde_json::to_vec(group).map_err(|error| format!("serialize group: {error}"))?;
            std::fs::write(&group_path, group_bytes)
                .map_err(|error| format!("write {}: {error}", group_path.display()))?;
            let _ = std::fs::remove_file(&progress_path);

            let executable = std::env::current_exe()
                .map_err(|error| format!("resolve current executable: {error}"))?;
            let mut command = Command::new(executable);
            command.args(std::env::args_os().skip(1));
            command.arg("--worker-group").arg(&group_path);
            command.arg("--worker-report").arg(&report_path);
            command.arg("--worker-progress").arg(&progress_path);
            command.env("NOTWIG_PLUGIN_PARITY", "1");
            command.stdin(Stdio::null());
            command.stdout(Stdio::inherit());
            command.stderr(Stdio::inherit());
            let mut child = command
                .spawn()
                .map_err(|error| format!("spawn group worker: {error}"))?;

            let started = Instant::now();
            let status = loop {
                match child.try_wait() {
                    Ok(Some(status)) => break Some(status),
                    Ok(None) => {}
                    Err(error) => return Err(format!("wait for group worker: {error}")),
                }
                if options.group_timeout_seconds > 0
                    && started.elapsed() >= Duration::from_secs(options.group_timeout_seconds)
                {
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
                }
                std::thread::sleep(Duration::from_millis(100));
            };

            let report = std::fs::read(&report_path)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok());
            if let Some(report) = report {
                return Ok(WorkerOutcome::Report(report));
            }
            let (error, timed_out) = match status {
                None => (
                    format!(
                        "group timed out after {} seconds",
                        options.group_timeout_seconds
                    ),
                    true,
                ),
                Some(status) => (
                    format!("group worker exited without a report ({status})"),
                    false,
                ),
            };
            Ok(WorkerOutcome::Crashed { error, timed_out })
        })();
        result.unwrap_or_else(WorkerOutcome::Infrastructure)
    }

    fn merge_crashes(
        mut report: serde_json::Value,
        crashes: &[(PluginDescriptor, String)],
    ) -> serde_json::Value {
        if crashes.is_empty() {
            return report;
        }
        if let Some(errors) = report
            .get_mut("errors")
            .and_then(serde_json::Value::as_array_mut)
        {
            for (_, error) in crashes {
                errors.push(serde_json::Value::String(error.clone()));
            }
        }
        if let Some(warnings) = report
            .get_mut("warnings")
            .and_then(serde_json::Value::as_array_mut)
        {
            for (descriptor, _) in crashes {
                warnings.push(serde_json::Value::String(format!(
                    "{} was excluded after its worker failed",
                    descriptor.format.prefix()
                )));
            }
        }
        if let Some(descriptors) = report
            .get_mut("descriptors")
            .and_then(serde_json::Value::as_array_mut)
        {
            for (descriptor, _) in crashes {
                if let Ok(value) =
                    serde_json::to_value(DescriptorReport::from_descriptor(descriptor))
                {
                    descriptors.push(value);
                }
            }
        }
        report["status"] = serde_json::Value::String("fail".into());
        report
    }

    fn array_len(value: &serde_json::Value, key: &str) -> usize {
        value
            .get(key)
            .and_then(serde_json::Value::as_array)
            .map_or(0, Vec::len)
    }

    #[derive(Default)]
    struct Summary {
        groups: usize,
        passed: usize,
        failed: usize,
        errors: usize,
        skipped: usize,
        failures: Vec<String>,
    }

    #[derive(Clone)]
    struct Options {
        sample_rate: u32,
        block_size: usize,
        seconds: f64,
        rounds: usize,
        seed: u64,
        audio_tolerance: f64,
        audio_max_tolerance: f64,
        gui_mean_tolerance: f64,
        gui_pixel_threshold: u8,
        gui_max_fraction: f64,
        gui_exact_match_fraction: f64,
        gui_shift_search: u32,
        gui_settle_ms: u64,
        gui: bool,
        audio: bool,
        include_instruments: bool,
        ignore_latency: bool,
        keep_all_artifacts: bool,
        formats: Option<BTreeSet<PluginFormat>>,
        filter: Option<String>,
        max_groups: Option<usize>,
        group_timeout_seconds: u64,
        jobs: usize,
        scan_cache: Option<PathBuf>,
        refresh_scan_cache: bool,
        report: PathBuf,
        artifacts: PathBuf,
        worker_group: Option<PathBuf>,
        worker_report: Option<PathBuf>,
        worker_progress: Option<PathBuf>,
    }

    impl Default for Options {
        fn default() -> Self {
            let report = std::env::var_os("NOTWIG_PLUGIN_PARITY_REPORT").map_or_else(
                || PathBuf::from("target/plugin-parity/report.json"),
                PathBuf::from,
            );
            let artifacts = std::env::var_os("NOTWIG_PLUGIN_PARITY_ARTIFACTS").map_or_else(
                || {
                    report
                        .parent()
                        .map_or_else(|| PathBuf::from("target/plugin-parity"), Path::to_path_buf)
                },
                PathBuf::from,
            );
            Self {
                sample_rate: 48_000,
                block_size: 512,
                seconds: 1.0,
                rounds: 3,
                seed: DEFAULT_SEED,
                audio_tolerance: 2.0e-3,
                audio_max_tolerance: 1.0e-2,
                gui_mean_tolerance: 2.0,
                gui_pixel_threshold: 8,
                gui_max_fraction: 0.01,
                gui_exact_match_fraction: 0.90,
                gui_shift_search: 256,
                gui_settle_ms: 600,
                gui: parity_gui_default(),
                audio: true,
                include_instruments: false,
                ignore_latency: false,
                keep_all_artifacts: false,
                formats: None,
                filter: None,
                max_groups: None,
                group_timeout_seconds: 180,
                jobs: 1,
                scan_cache: None,
                refresh_scan_cache: false,
                report,
                artifacts,
                worker_group: None,
                worker_report: None,
                worker_progress: None,
            }
        }
    }

    impl Options {
        const HELP: &'static str = "\
Usage: plugin_format_parity [options]

Options:
  --filter=TEXT             Only groups whose name or vendor contains TEXT
  --formats=a,b,c           Restrict to formats (clap, vst3, vst2, lv2, au, au3)
  --seed=N                  Deterministic parameter seed (default: 0x4e6f747769670001)
  --rounds=N                Randomized renders per plugin group (default: 3)
  --seconds=N               Audio clip length per render (default: 1.0)
  --sample-rate=N           Render sample rate (default: 48000)
  --block-size=N            Render block size (default: 512)
  --audio-tolerance=F       Max RMS sample difference (default: 0.002)
  --audio-max-tolerance=F   Max absolute sample difference (default: 0.01)
  --gui-mean-tolerance=F    Mean per-channel pixel difference (default: 2.0)
  --gui-pixel-threshold=N   Per-channel diff that counts as changed (default: 8)
  --gui-max-fraction=F      Max fraction of changed pixels (default: 0.01)
  --gui-exact-match-fraction=F
                            Required exact-match pixel fraction (default: 0.90)
  --gui-shift-search=N      Search radius in pixels for shifted UI content (default: 256)
  --gui-settle-ms=N         Time to pump editors before capture (default: 600)
  --no-gui                  Skip editor size/content comparison
  --gui                     Force editor size/content comparison
  --no-audio                Skip audio rendering comparison
  --include-instruments     Include instruments that expose stereo audio I/O
  --ignore-latency          Do not fail groups whose reported latency differs
  --keep-all-artifacts      Save screenshots/WAVs for passing groups too
  --max-groups=N            Stop after N candidate groups
  --group-timeout-seconds=N Kill and fail a group that runs longer than N (default: 180)
  --jobs=N                  Run N plugin groups concurrently (default: 1)
  --scan-cache=PATH         Load descriptors from PATH, or scan and save if missing
  --refresh-scan-cache      Force a fresh scan even when the cache exists
  --report=PATH             JSON report path
  --artifacts=PATH          Artifact directory
  -h, --help                Show this help
";

        fn parse(args: impl Iterator<Item = String>) -> Result<Self, String> {
            let mut options = Self::default();
            let mut args = args.peekable();
            while let Some(arg) = args.next() {
                match arg.as_str() {
                    "-h" | "--help" => {
                        print!("{}", Self::HELP);
                        std::process::exit(0);
                    }
                    "--no-gui" => options.gui = false,
                    "--gui" => options.gui = true,
                    "--no-audio" => options.audio = false,
                    "--include-instruments" => options.include_instruments = true,
                    "--ignore-latency" => options.ignore_latency = true,
                    "--keep-all-artifacts" => options.keep_all_artifacts = true,
                    "--refresh-scan-cache" => options.refresh_scan_cache = true,
                    _ => {
                        let (key, value) = arg
                            .split_once('=')
                            .map_or((arg.as_str(), None), |(key, value)| (key, Some(value)));
                        let take_value = |args: &mut std::iter::Peekable<_>| {
                            value
                                .map(ToString::to_string)
                                .or_else(|| args.next())
                                .ok_or_else(|| format!("{key} requires a value"))
                        };
                        match key {
                            "--filter" => options.filter = Some(take_value(&mut args)?),
                            "--formats" => {
                                let list = take_value(&mut args)?;
                                let mut formats = BTreeSet::new();
                                for name in list.split(',').map(str::trim).filter(|s| !s.is_empty())
                                {
                                    formats.insert(parse_format(name).ok_or_else(|| {
                                        format!("unknown plugin format {name:?}")
                                    })?);
                                }
                                options.formats = Some(formats);
                            }
                            "--seed" => {
                                options.seed = parse_value(&take_value(&mut args)?)?;
                            }
                            "--rounds" => {
                                options.rounds =
                                    parse_value::<usize>(&take_value(&mut args)?)?.max(1);
                            }
                            "--seconds" => {
                                options.seconds =
                                    parse_value::<f64>(&take_value(&mut args)?)?.max(0.01);
                            }
                            "--sample-rate" => {
                                options.sample_rate =
                                    parse_value::<u32>(&take_value(&mut args)?)?.max(1);
                            }
                            "--block-size" => {
                                options.block_size =
                                    parse_value::<usize>(&take_value(&mut args)?)?.max(1);
                            }
                            "--audio-tolerance" => {
                                options.audio_tolerance =
                                    parse_value::<f64>(&take_value(&mut args)?)?;
                            }
                            "--audio-max-tolerance" => {
                                options.audio_max_tolerance =
                                    parse_value::<f64>(&take_value(&mut args)?)?;
                            }
                            "--gui-mean-tolerance" => {
                                options.gui_mean_tolerance =
                                    parse_value::<f64>(&take_value(&mut args)?)?;
                            }
                            "--gui-pixel-threshold" => {
                                options.gui_pixel_threshold =
                                    parse_value::<u8>(&take_value(&mut args)?)?;
                            }
                            "--gui-max-fraction" => {
                                options.gui_max_fraction =
                                    parse_value::<f64>(&take_value(&mut args)?)?;
                            }
                            "--gui-exact-match-fraction" => {
                                options.gui_exact_match_fraction =
                                    parse_value::<f64>(&take_value(&mut args)?)?;
                            }
                            "--gui-shift-search" => {
                                options.gui_shift_search =
                                    parse_value::<u32>(&take_value(&mut args)?)?;
                            }
                            "--gui-settle-ms" => {
                                options.gui_settle_ms =
                                    parse_value::<u64>(&take_value(&mut args)?)?;
                            }
                            "--max-groups" => {
                                options.max_groups =
                                    Some(parse_value::<usize>(&take_value(&mut args)?)?);
                            }
                            "--group-timeout-seconds" => {
                                options.group_timeout_seconds =
                                    parse_value::<u64>(&take_value(&mut args)?)?;
                            }
                            "--jobs" => {
                                options.jobs =
                                    parse_value::<usize>(&take_value(&mut args)?)?.max(1);
                            }
                            "--scan-cache" => {
                                options.scan_cache = Some(PathBuf::from(take_value(&mut args)?));
                            }
                            "--refresh-scan-cache" => {
                                options.refresh_scan_cache = true;
                            }
                            "--worker-group" => {
                                options.worker_group = Some(PathBuf::from(take_value(&mut args)?));
                            }
                            "--worker-report" => {
                                options.worker_report = Some(PathBuf::from(take_value(&mut args)?));
                            }
                            "--worker-progress" => {
                                options.worker_progress =
                                    Some(PathBuf::from(take_value(&mut args)?));
                            }
                            "--report" => {
                                options.report = PathBuf::from(take_value(&mut args)?);
                            }
                            "--artifacts" => {
                                options.artifacts = PathBuf::from(take_value(&mut args)?);
                            }
                            _ => return Err(format!("unknown argument {arg:?}")),
                        }
                    }
                }
            }
            Ok(options)
        }

        fn report_options(&self) -> ReportOptions {
            ReportOptions {
                sample_rate: self.sample_rate,
                block_size: self.block_size,
                seconds: self.seconds,
                rounds: self.rounds,
                seed: self.seed,
                audio_tolerance: self.audio_tolerance,
                audio_max_tolerance: self.audio_max_tolerance,
                gui_mean_tolerance: self.gui_mean_tolerance,
                gui_pixel_threshold: self.gui_pixel_threshold,
                gui_max_fraction: self.gui_max_fraction,
                gui_exact_match_fraction: self.gui_exact_match_fraction,
                gui_shift_search: self.gui_shift_search,
                jobs: self.jobs,
                scan_cache: self.scan_cache.clone(),
                refresh_scan_cache: self.refresh_scan_cache,
                include_instruments: self.include_instruments,
                ignore_latency: self.ignore_latency,
                formats: self
                    .formats
                    .as_ref()
                    .map(|formats| formats.iter().copied().collect()),
            }
        }
    }

    fn parse_value<T: std::str::FromStr>(value: &str) -> Result<T, String> {
        value
            .parse()
            .map_err(|_| format!("invalid value {value:?}"))
    }

    fn parse_format(value: &str) -> Option<PluginFormat> {
        match value.to_ascii_lowercase().as_str() {
            "clap" => Some(PluginFormat::Clap),
            "vst3" => Some(PluginFormat::Vst3),
            "vst2" | "vst" => Some(PluginFormat::Vst2),
            "lv2" => Some(PluginFormat::Lv2),
            "au" | "au2" => Some(PluginFormat::Au),
            "au3" => Some(PluginFormat::Au3),
            _ => None,
        }
    }

    fn parity_gui_default() -> bool {
        if cfg!(not(target_os = "linux")) {
            return true;
        }
        let forced_x11 = std::env::var("EFFEKT_PLUGIN_EDITOR_BACKEND")
            .is_ok_and(|value| value.eq_ignore_ascii_case("x11"));
        let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some() && !forced_x11;
        !wayland && std::env::var_os("DISPLAY").is_some()
    }

    fn now_utc() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .and_then(|duration| i64::try_from(duration.as_secs()).ok())
            .unwrap_or(0)
    }

    fn panic_message(payload: &Box<dyn std::any::Any + Send>) -> &str {
        if let Some(message) = payload.downcast_ref::<&'static str>() {
            message
        } else if let Some(message) = payload.downcast_ref::<String>() {
            message.as_str()
        } else {
            "<non-string panic payload>"
        }
    }

    fn normalize_name(value: &str) -> String {
        value
            .chars()
            .filter(|character| character.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    }

    fn normalize_param_name(value: &str) -> String {
        let base = value.split('(').next().unwrap_or(value);
        normalize_name(base)
    }

    fn safe_name(value: &str) -> String {
        let mut name: String = value
            .chars()
            .map(|character| {
                if character.is_ascii_alphanumeric() {
                    character.to_ascii_lowercase()
                } else {
                    '_'
                }
            })
            .collect();
        name.truncate(90);
        if name.is_empty() {
            name.push_str("plugin");
        }
        name
    }

    #[derive(Clone, Serialize, Deserialize)]
    struct Group {
        name: String,
        vendor: String,
        descriptors: Vec<PluginDescriptor>,
    }

    impl Group {
        fn label(&self) -> String {
            if self.vendor.is_empty() {
                self.name.clone()
            } else {
                format!("{} — {}", self.name, self.vendor)
            }
        }

        fn key(&self) -> String {
            format!(
                "{}::{}",
                normalize_name(&self.name),
                normalize_name(&self.vendor)
            )
        }
    }

    fn build_groups(descriptors: Vec<PluginDescriptor>, options: &Options) -> Vec<Group> {
        let mut by_name: BTreeMap<String, BTreeMap<String, Vec<PluginDescriptor>>> =
            BTreeMap::new();
        for descriptor in descriptors {
            if !descriptor.format.enabled() {
                continue;
            }
            if let Some(formats) = &options.formats
                && !formats.contains(&descriptor.format)
            {
                continue;
            }
            by_name
                .entry(normalize_name(&descriptor.name))
                .or_default()
                .entry(normalize_name(&descriptor.vendor))
                .or_default()
                .push(descriptor);
        }

        let mut groups = Vec::new();
        for (_, mut vendors) in by_name {
            if let Some(mut missing_vendor) = vendors.remove("") {
                if vendors.len() == 1 {
                    if let Some((_, descriptors)) = vendors.iter_mut().next() {
                        descriptors.append(&mut missing_vendor);
                    }
                } else {
                    vendors.insert(String::new(), missing_vendor);
                }
            }
            for (vendor, mut descriptors) in vendors {
                descriptors.sort_by(|a, b| a.path.cmp(&b.path).then_with(|| a.uid.cmp(&b.uid)));
                let mut by_format: BTreeMap<PluginFormat, PluginDescriptor> = BTreeMap::new();
                for descriptor in descriptors {
                    by_format.entry(descriptor.format).or_insert(descriptor);
                }
                if by_format.len() < 2 {
                    continue;
                }
                let descriptors: Vec<_> = by_format.into_values().collect();
                let name = descriptors
                    .iter()
                    .map(|descriptor| descriptor.name.as_str())
                    .next()
                    .unwrap_or_default()
                    .to_string();
                let group = Group {
                    name,
                    vendor: descriptors
                        .iter()
                        .map(|descriptor| descriptor.vendor.as_str())
                        .find(|vendor| !vendor.is_empty())
                        .unwrap_or(vendor.as_str())
                        .to_string(),
                    descriptors,
                };
                if let Some(filter) = &options.filter {
                    let needle = filter.to_ascii_lowercase();
                    if !group.name.to_ascii_lowercase().contains(&needle)
                        && !group.vendor.to_ascii_lowercase().contains(&needle)
                    {
                        continue;
                    }
                }
                groups.push(group);
            }
        }
        groups.sort_by(|a, b| {
            a.name
                .cmp(&b.name)
                .then_with(|| a.vendor.cmp(&b.vendor))
                .then_with(|| a.key().cmp(&b.key()))
        });
        groups
    }

    struct LoadedFormat {
        descriptor: PluginDescriptor,
        instance: Box<dyn PluginInstance>,
        capabilities: PluginCapabilities,
        audio_capable: bool,
        params: Vec<ParamSpec>,
        latency: u32,
        default_rms: f64,
        parameter_mismatches: Vec<String>,
        rounds: Vec<Vec<f32>>,
        errors: Vec<String>,
    }

    fn set_progress(options: &Options, type_id: Option<&str>, phase: &str) {
        let Some(path) = &options.worker_progress else {
            return;
        };
        let body = format!("{phase}\n{}", type_id.unwrap_or_default());
        let temporary = path.with_extension("progress.tmp");
        if std::fs::write(&temporary, body).is_ok() {
            let _ = std::fs::remove_file(path);
            let _ = std::fs::rename(&temporary, path);
        }
    }

    fn read_progress(path: &Path) -> Option<(String, String)> {
        let text = std::fs::read_to_string(path).ok()?;
        let (phase, type_id) = text.split_once('\n')?;
        (!type_id.is_empty()).then(|| (phase.to_owned(), type_id.to_owned()))
    }

    fn run_group(
        host: &mut PluginHost,
        window_host: Option<&mut WindowHost>,
        group: &Group,
        options: &Options,
    ) -> GroupReport {
        set_progress(options, None, "start");
        let config = RenderConfig {
            sample_rate: options.sample_rate,
            max_block_size: options.block_size,
            channels: 2,
            tempo_bpm: 120.0,
        };
        let input = test_signal(options.sample_rate, options.seconds);
        let mut errors = Vec::new();
        let mut warnings = Vec::new();
        let mut loaded = Vec::new();
        let mut audio_report = AudioReport::default();

        if options.audio {
            for descriptor in &group.descriptors {
                if descriptor.is_instrument && !options.include_instruments {
                    warnings.push(format!(
                        "{} skipped: instruments are excluded (use --include-instruments)",
                        descriptor.format.prefix()
                    ));
                    continue;
                }
                set_progress(options, Some(&descriptor.type_id), "audio-load");
                match load_format(host, descriptor, config) {
                    LoadOutcome::Loaded(format) => loaded.push(format),
                    LoadOutcome::Skipped(reason) => {
                        warnings.push(format!("{} skipped: {reason}", descriptor.format.prefix()));
                    }
                    LoadOutcome::Failed(error) => {
                        errors.push(format!("{}: {error}", descriptor.format.prefix()));
                    }
                }
            }

            let shared_params = shared_visible_params(&loaded);
            if shared_params.is_empty() {
                warnings.push(
                    "no visible parameter names are shared across the installed formats; audio was compared with default state"
                        .into(),
                );
            } else {
                for format in loaded.iter().filter(|format| format.audio_capable) {
                    let names = randomizable_param_names(&format.params);
                    let missing: Vec<_> = shared_params
                        .iter()
                        .filter(|name| !names.contains(*name))
                        .take(8)
                        .cloned()
                        .collect();
                    if !missing.is_empty() {
                        warnings.push(format!(
                            "{} is missing shared parameter name(s) {:?}",
                            format.descriptor.format.prefix(),
                            missing
                        ));
                    }
                    let extra = names.difference(&shared_params).count();
                    if extra > 0 {
                        warnings.push(format!(
                            "{} exposes {extra} visible parameter(s) not shared by every format",
                            format.descriptor.format.prefix()
                        ));
                    }
                }
            }

            run_audio(
                &mut loaded,
                &input,
                config,
                &shared_params,
                options,
                group,
                &mut audio_report,
                &mut errors,
            );

            let latencies: BTreeSet<u32> = loaded
                .iter()
                .filter(|format| format.audio_capable)
                .map(|format| format.latency)
                .collect();
            if !options.ignore_latency && latencies.len() > 1 {
                errors.push(format!(
                    "reported latency differs across formats: {:?}",
                    loaded
                        .iter()
                        .map(|format| (format.descriptor.format.prefix(), format.latency))
                        .collect::<Vec<_>>()
                ));
            }
        } else {
            audio_report.skipped =
                Some("disabled by --no-audio; formats are loaded only for editor capture".into());
            for descriptor in &group.descriptors {
                if descriptor.is_instrument && !options.include_instruments {
                    warnings.push(format!(
                        "{} skipped: instruments are excluded (use --include-instruments)",
                        descriptor.format.prefix()
                    ));
                }
            }
        }

        let mut gui_report = GuiReport::default();
        if options.gui {
            if options.audio {
                if let Some(window_host) = window_host {
                    run_gui(
                        window_host,
                        &loaded,
                        options,
                        group,
                        &mut gui_report,
                        &mut errors,
                        &mut warnings,
                    );
                } else {
                    gui_report.skipped = Some("native window host unavailable".into());
                }
            } else {
                let candidates: Vec<_> = group
                    .descriptors
                    .iter()
                    .filter(|descriptor| options.include_instruments || !descriptor.is_instrument)
                    .map(|descriptor| (descriptor, true))
                    .collect();
                if let Some(window_host) = window_host {
                    run_gui_for(
                        window_host,
                        &candidates,
                        options,
                        group,
                        &mut gui_report,
                        &mut errors,
                        &mut warnings,
                    );
                } else {
                    gui_report.skipped = Some("native window host unavailable".into());
                }
            }
        } else if cfg!(target_os = "macos") {
            gui_report.skipped =
                Some("disabled by --no-gui or because no X11 display is available".into());
        } else {
            gui_report.skipped =
                Some("editor capture is not implemented on Linux/Windows; pass --no-gui".into());
        }

        let fail = !errors.is_empty()
            || audio_report
                .comparisons
                .iter()
                .any(|comparison| !comparison.pass)
            || gui_report
                .comparisons
                .iter()
                .any(|comparison| !comparison.pass);
        let comparable_formats = if options.audio {
            loaded.len()
        } else {
            gui_report.formats.len()
        };
        let skipped = comparable_formats < 2 && errors.is_empty();
        let status = if fail {
            "fail"
        } else if skipped {
            "skip"
        } else {
            "pass"
        };

        let keep_artifacts = options.keep_all_artifacts || fail;
        set_progress(options, None, "artifacts");
        let artifacts = if keep_artifacts {
            match write_group_artifacts(group, &input, &loaded, &gui_report, options) {
                Ok(paths) => Some(paths),
                Err(error) => {
                    errors.push(format!("could not write artifacts: {error}"));
                    None
                }
            }
        } else {
            None
        };
        let status = if errors.is_empty() { status } else { "fail" };

        let report = GroupReport {
            name: group.name.clone(),
            vendor: group.vendor.clone(),
            status: status.into(),
            descriptors: if loaded.is_empty() {
                group
                    .descriptors
                    .iter()
                    .filter(|descriptor| options.include_instruments || !descriptor.is_instrument)
                    .map(DescriptorReport::from_descriptor)
                    .collect()
            } else {
                loaded
                    .iter()
                    .map(|format| DescriptorReport {
                        format: format.descriptor.format,
                        name: format.descriptor.name.clone(),
                        vendor: format.descriptor.vendor.clone(),
                        uid: format.descriptor.uid.clone(),
                        version: format.descriptor.version.clone(),
                        path: format.descriptor.path.clone(),
                        capabilities: Some(format.capabilities),
                        parameter_count: format.params.len(),
                        latency_samples: format.latency,
                    })
                    .collect()
            },
            audio: audio_report,
            gui: gui_report,
            warnings,
            errors,
            artifacts,
        };
        // A number of third-party plugins crash during unload/teardown. The worker
        // exits as soon as the report is written, so leaking the loaded instances
        // avoids losing an otherwise complete comparison to a shutdown crash.
        std::mem::forget(loaded);
        set_progress(options, None, "done");
        report
    }

    enum LoadOutcome {
        Loaded(LoadedFormat),
        Skipped(String),
        Failed(String),
    }

    fn load_format(
        host: &mut PluginHost,
        descriptor: &PluginDescriptor,
        config: RenderConfig,
    ) -> LoadOutcome {
        let mut instance = match host.load(descriptor) {
            Ok(instance) => instance,
            Err(error) => return LoadOutcome::Failed(format!("load failed: {error}")),
        };
        let capabilities = instance.capabilities();
        let audio_capable = capabilities.audio_inputs >= 2 && capabilities.audio_outputs >= 2;
        if !audio_capable {
            if descriptor.is_instrument {
                // Instruments are often zero-input. Keep them for GUI-only
                // comparison when the caller opted into instruments.
                let params = instance.describe_parameters();
                return LoadOutcome::Loaded(LoadedFormat {
                    descriptor: descriptor.clone(),
                    instance,
                    capabilities,
                    audio_capable: false,
                    params,
                    latency: 0,
                    default_rms: 0.0,
                    parameter_mismatches: Vec::new(),
                    rounds: Vec::new(),
                    errors: Vec::new(),
                });
            }
            return LoadOutcome::Skipped(format!(
                "not a stereo effect (inputs {}, outputs {})",
                capabilities.audio_inputs, capabilities.audio_outputs
            ));
        }
        if let Err(error) = instance.prepare(config) {
            return LoadOutcome::Failed(format!("prepare failed: {error}"));
        }
        let transport = TransportInfo::default();
        let context = ProcessContext {
            config,
            sample_position: 0,
            playing: true,
            tempo_bpm: config.tempo_bpm,
            transport: &transport,
        };
        let mut block = vec![0.0_f32; config.max_block_size * 2];
        let status = instance.process(&context, &mut block, &[]);
        if status.overloaded {
            return LoadOutcome::Failed("warm-up block reported overload".into());
        }
        let latency = instance.latency().samples;
        let params = instance.describe_parameters();
        LoadOutcome::Loaded(LoadedFormat {
            descriptor: descriptor.clone(),
            instance,
            capabilities,
            audio_capable,
            params,
            latency,
            default_rms: 0.0,
            parameter_mismatches: Vec::new(),
            rounds: Vec::new(),
            errors: Vec::new(),
        })
    }

    fn randomizable(param: &ParamSpec) -> bool {
        let name = normalize_param_name(&param.name);
        let control = ["bypass", "mute", "power", "enable", "active"]
            .iter()
            .any(|needle| name.contains(needle));
        param.flags.visible && param.flags.automatable && !control
    }

    fn randomizable_param_names(params: &[ParamSpec]) -> BTreeSet<String> {
        params
            .iter()
            .filter(|param| randomizable(param))
            .map(|param| normalize_param_name(&param.name))
            .collect()
    }

    fn shared_visible_params(formats: &[LoadedFormat]) -> BTreeSet<String> {
        let mut iter = formats.iter().filter(|format| format.audio_capable);
        let Some(first) = iter.next() else {
            return BTreeSet::new();
        };
        let mut shared = randomizable_param_names(&first.params);
        for format in iter {
            let names = randomizable_param_names(&format.params);
            shared = shared.intersection(&names).cloned().collect();
        }
        shared
    }

    fn param_map(params: &[ParamSpec]) -> BTreeMap<String, &ParamSpec> {
        let mut map = BTreeMap::new();
        for param in params.iter().filter(|param| randomizable(param)) {
            map.entry(normalize_param_name(&param.name))
                .or_insert(param);
        }
        map
    }

    #[allow(clippy::too_many_arguments)]
    fn run_audio(
        loaded: &mut [LoadedFormat],
        input: &[f32],
        config: RenderConfig,
        shared_params: &BTreeSet<String>,
        options: &Options,
        group: &Group,
        report: &mut AudioReport,
        errors: &mut Vec<String>,
    ) {
        let audio_indices: Vec<usize> = loaded
            .iter()
            .enumerate()
            .filter(|(_, format)| format.audio_capable)
            .map(|(index, _)| index)
            .collect();
        if audio_indices.len() < 2 {
            report.skipped = Some("fewer than two usable audio formats".into());
            return;
        }
        let mut values = Vec::with_capacity(options.rounds);
        for round in 0..options.rounds {
            let seed = options.seed
                ^ stable_hash(&group.key())
                ^ (u64::try_from(round)
                    .unwrap_or(u64::MAX)
                    .wrapping_mul(0x9e37_79b9_7f4a_7c15));
            values.push(random_param_values(seed, shared_params));
        }
        for index in &audio_indices {
            let format = &mut loaded[*index];
            set_progress(options, Some(&format.descriptor.type_id), "audio-default");
            let mut default_errors = Vec::new();
            let output = render_clip(format, config, input, &mut default_errors);
            format.default_rms = signal_rms(&output);
            if !default_errors.is_empty() {
                format.errors.extend(
                    default_errors
                        .into_iter()
                        .map(|error| format!("default state: {error}")),
                );
            }
        }
        for (round_index, round_values) in values.iter().enumerate() {
            for index in &audio_indices {
                let format = &mut loaded[*index];
                set_progress(options, Some(&format.descriptor.type_id), "audio-round");
                let mut round_errors = Vec::new();
                let output = render_round(format, config, input, round_values, &mut round_errors);
                check_parameter_readback(format, round_values, round_index);
                if !round_errors.is_empty() {
                    format.errors.extend(
                        round_errors
                            .into_iter()
                            .map(|error| format!("round {}: {error}", round_index + 1)),
                    );
                }
                format.rounds.push(output);
            }
        }

        let reference_index = audio_indices[0];
        let reference = &loaded[reference_index];
        for round in 0..options.rounds {
            let reference_output = reference.rounds.get(round).map_or(&[][..], Vec::as_slice);
            for index in &audio_indices[1..] {
                let format = &loaded[*index];
                let output = format.rounds.get(round).map_or(&[][..], Vec::as_slice);
                let comparison = compare_audio(
                    reference,
                    reference_output,
                    format,
                    output,
                    options.audio_tolerance,
                    options.audio_max_tolerance,
                    round,
                    options,
                );
                if !comparison.pass {
                    errors.push(format!(
                        "{} round {} differs from {} (max {:.6}, rms {:.6})",
                        format.descriptor.format.prefix(),
                        round + 1,
                        reference.descriptor.format.prefix(),
                        comparison.max_abs_diff,
                        comparison.rms_diff
                    ));
                }
                report.comparisons.push(comparison);
            }
        }
        let audible_defaults: Vec<_> = loaded
            .iter()
            .filter(|format| format.audio_capable && format.default_rms > 1.0e-6)
            .map(|format| format.descriptor.format)
            .collect();
        if audible_defaults.len() >= 2 {
            for format in loaded.iter().filter(|format| format.audio_capable) {
                if format.default_rms <= 1.0e-6 {
                    errors.push(format!(
                        "{} produced silence with default parameters while {} did not",
                        format.descriptor.format.prefix(),
                        audible_defaults
                            .iter()
                            .map(|format| format.prefix())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                }
            }
        }
        for index in &audio_indices {
            let format = &loaded[*index];
            let mut rms = Vec::with_capacity(format.rounds.len());
            for output in &format.rounds {
                rms.push(signal_rms(output));
            }
            report.formats.push(FormatAudioSummary {
                format: format.descriptor.format,
                latency_samples: format.latency,
                parameter_count: format.params.len(),
                rounds: format.rounds.len(),
                default_rms: format.default_rms,
                parameter_mismatches: format.parameter_mismatches.clone(),
                rms,
                errors: format.errors.clone(),
            });
        }
    }

    fn check_parameter_readback(
        format: &mut LoadedFormat,
        values: &BTreeMap<String, f32>,
        round: usize,
    ) {
        let by_name = param_map(&format.params);
        for (name, requested) in values {
            let Some(spec) = by_name.get(name) else {
                continue;
            };
            // Bool/enum readback lands on a quantized step; that is expected
            // and not evidence that the write was ignored.
            if !matches!(spec.kind, notwig_core::dsp::ParamKind::Continuous) {
                continue;
            }
            let Some(actual) = format.instance.parameter_value(spec.id) else {
                continue;
            };
            let actual_norm = spec.norm(&ParamValue::F64(actual)).0;
            // A plugin that quantizes a continuous parameter may land up to
            // half a step away from the requested normalized value.
            let quantization = spec.range.step.map_or(0.0, |step| {
                let span = (spec.range.max - spec.range.min).max(f64::EPSILON);
                (step / span) * 0.5
            });
            if (f64::from(actual_norm) - f64::from(*requested)).abs() > 0.02 + quantization + 1.0e-4
            {
                format.parameter_mismatches.push(format!(
                    "round {}: {} requested {:.3}, read back {:.3}",
                    round + 1,
                    spec.name,
                    requested,
                    actual_norm
                ));
            }
        }
    }

    fn render_round(
        format: &mut LoadedFormat,
        config: RenderConfig,
        input: &[f32],
        values: &BTreeMap<String, f32>,
        errors: &mut Vec<String>,
    ) -> Vec<f32> {
        if let Err(error) = format.instance.prepare(config) {
            errors.push(format!("prepare failed: {error}"));
            return Vec::new();
        }
        let by_name = param_map(&format.params);
        for (name, norm) in values {
            let Some(spec) = by_name.get(name) else {
                continue;
            };
            let value = spec.value_from_norm(Norm01::clamped(*norm));
            if value.as_f64().is_some_and(|value| !value.is_finite()) {
                errors.push(format!(
                    "parameter {:?} produced a non-finite value",
                    spec.name
                ));
                continue;
            }
            format.instance.set_param(spec.id, &value);
        }
        render_clip(format, config, input, errors)
    }

    fn render_clip(
        format: &mut LoadedFormat,
        config: RenderConfig,
        input: &[f32],
        errors: &mut Vec<String>,
    ) -> Vec<f32> {
        let transport = TransportInfo::default();
        let mut output = Vec::with_capacity(input.len());
        let mut sample_position = 0_u64;
        for chunk in input.chunks(config.max_block_size * 2) {
            let mut block = chunk.to_vec();
            let frames = block.len() / 2;
            let context = ProcessContext {
                config,
                sample_position,
                playing: true,
                tempo_bpm: config.tempo_bpm,
                transport: &transport,
            };
            let status: ProcessStatus = format.instance.process(&context, &mut block, &[]);
            if status.overloaded {
                errors.push(format!(
                    "process block at sample {sample_position} overloaded"
                ));
                break;
            }
            output.extend_from_slice(&block);
            sample_position += u64::try_from(frames).unwrap_or(0);
        }
        output
    }

    fn random_param_values(seed: u64, names: &BTreeSet<String>) -> BTreeMap<String, f32> {
        let mut rng = SplitMix64::new(seed);
        names
            .iter()
            .map(|name| (name.clone(), rng.next_f32()))
            .collect()
    }

    fn stable_hash(value: &str) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325_u64;
        for byte in value.bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash
    }

    struct SplitMix64 {
        state: u64,
    }

    impl SplitMix64 {
        fn new(seed: u64) -> Self {
            Self { state: seed }
        }

        fn next_u64(&mut self) -> u64 {
            self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = self.state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }

        fn next_f32(&mut self) -> f32 {
            let value = self.next_u64() >> 40;
            value as f32 / (1_u32 << 24) as f32
        }
    }

    fn test_signal(sample_rate: u32, seconds: f64) -> Vec<f32> {
        let frames = (f64::from(sample_rate) * seconds).round().max(1.0) as usize;
        let mut signal = Vec::with_capacity(frames * 2);
        let mut noise = SplitMix64::new(0x6e6f_6973_6500_0001);
        for frame in 0..frames {
            let time = frame as f64 / f64::from(sample_rate);
            let left = 0.22 * (std::f64::consts::TAU * 440.0 * time).sin()
                + 0.08 * (std::f64::consts::TAU * 1_234.0 * time).sin()
                + 0.03 * (f64::from(noise.next_f32()) * 2.0 - 1.0);
            let right = 0.2 * (std::f64::consts::TAU * 523.25 * time).sin()
                + 0.07 * (std::f64::consts::TAU * 1_760.0 * time).sin()
                + 0.03 * (f64::from(noise.next_f32()) * 2.0 - 1.0);
            signal.push(left as f32);
            signal.push(right as f32);
        }
        signal
    }

    fn align<'a>(
        reference: &'a [f32],
        format: &'a [f32],
        reference_latency: u32,
        latency: u32,
    ) -> (&'a [f32], &'a [f32]) {
        let reference_start = usize::try_from(reference_latency)
            .unwrap_or(usize::MAX)
            .min(reference.len());
        let format_start = usize::try_from(latency)
            .unwrap_or(usize::MAX)
            .min(format.len());
        let length = (reference.len() - reference_start).min(format.len() - format_start);
        (
            &reference[reference_start..reference_start + length],
            &format[format_start..format_start + length],
        )
    }

    fn compare_audio(
        reference: &LoadedFormat,
        reference_output: &[f32],
        format: &LoadedFormat,
        output: &[f32],
        tolerance: f64,
        max_tolerance: f64,
        round: usize,
        options: &Options,
    ) -> AudioComparison {
        let (aligned_reference, aligned_format) =
            align(reference_output, output, reference.latency, format.latency);
        let mut max_abs_diff = 0.0_f64;
        let mut squared_sum = 0.0_f64;
        let mut reference_squared_sum = 0.0_f64;
        let mut format_squared_sum = 0.0_f64;
        let mut compared = 0_usize;
        for (left, right) in aligned_reference.iter().zip(aligned_format) {
            let left = f64::from(*left);
            let right = f64::from(*right);
            let diff = (left - right).abs();
            max_abs_diff = max_abs_diff.max(diff);
            squared_sum += diff * diff;
            reference_squared_sum += left * left;
            format_squared_sum += right * right;
            compared += 1;
        }
        let rms_diff = if compared == 0 {
            0.0
        } else {
            (squared_sum / compared as f64).sqrt()
        };
        let reference_rms = if compared == 0 {
            0.0
        } else {
            (reference_squared_sum / compared as f64).sqrt()
        };
        let format_rms = if compared == 0 {
            0.0
        } else {
            (format_squared_sum / compared as f64).sqrt()
        };
        let latency_mismatch = reference.latency != format.latency;
        let pass = compared > 0
            && max_abs_diff <= max_tolerance
            && rms_diff <= tolerance
            && (!latency_mismatch || options.ignore_latency);
        AudioComparison {
            reference_format: reference.descriptor.format,
            format: format.descriptor.format,
            round: round + 1,
            reference_latency: reference.latency,
            latency: format.latency,
            latency_mismatch,
            compared_samples: compared,
            max_abs_diff,
            rms_diff,
            reference_rms,
            format_rms,
            pass,
        }
    }

    fn signal_rms(signal: &[f32]) -> f64 {
        if signal.is_empty() {
            return 0.0;
        }
        let sum: f64 = signal
            .iter()
            .map(|sample| {
                let sample = f64::from(*sample);
                sample * sample
            })
            .sum();
        (sum / signal.len() as f64).sqrt()
    }

    fn run_gui(
        window_host: &mut WindowHost,
        loaded: &[LoadedFormat],
        options: &Options,
        group: &Group,
        report: &mut GuiReport,
        errors: &mut Vec<String>,
        warnings: &mut Vec<String>,
    ) {
        let candidates: Vec<_> = loaded
            .iter()
            .map(|format| (&format.descriptor, format.capabilities.has_editor))
            .collect();
        run_gui_for(
            window_host,
            &candidates,
            options,
            group,
            report,
            errors,
            warnings,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn run_gui_for(
        window_host: &mut WindowHost,
        candidates: &[(&PluginDescriptor, bool)],
        options: &Options,
        group: &Group,
        report: &mut GuiReport,
        errors: &mut Vec<String>,
        warnings: &mut Vec<String>,
    ) {
        let supported: Vec<_> = candidates
            .iter()
            .filter(|(_, has_editor)| *has_editor)
            .map(|(descriptor, _)| *descriptor)
            .collect();
        if supported.len() < 2 {
            report.skipped = Some(format!(
                "fewer than two formats report an editor ({} of {})",
                supported.len(),
                candidates.len()
            ));
            return;
        }
        let probe = test_signal(options.sample_rate, 0.5);
        let mut captures = Vec::new();
        for descriptor in &supported {
            set_progress(options, Some(&descriptor.type_id), "editor-open");
            match capture_editor(window_host, descriptor, options, &probe) {
                Ok(capture) => {
                    set_progress(options, Some(&descriptor.type_id), "editor-captured");
                    captures.push(capture);
                }
                Err(error) if error.contains("plugin has no editor") => {
                    warnings.push(format!(
                        "{} has no editor: {error}",
                        descriptor.format.prefix()
                    ));
                }
                Err(error) => errors.push(format!(
                    "{} editor capture failed: {error}",
                    descriptor.format.prefix()
                )),
            }
        }
        if captures.len() < 2 {
            report.skipped = Some("fewer than two editor captures succeeded".into());
            return;
        }
        if captures.len() < supported.len() {
            warnings.push("some formats with an advertised editor could not be captured".into());
        }
        let reference = &captures[0];
        for capture in &captures[1..] {
            let comparison = compare_gui(reference, capture, options);
            if !comparison.pass {
                if !comparison.size_match {
                    errors.push(format!(
                        "{} GUI logical size {:?} differs from {} size {:?}",
                        capture.format.prefix(),
                        comparison.size,
                        reference.format.prefix(),
                        comparison.reference_size
                    ));
                } else if !comparison.dimensions_match {
                    errors.push(format!(
                        "{} GUI image size {:?} differs from {} image size {:?}",
                        capture.format.prefix(),
                        comparison.pixels,
                        reference.format.prefix(),
                        comparison.reference_pixels
                    ));
                } else if comparison.content_matches_after_shift {
                    errors.push(format!(
                        "GUI content for {} is shifted by ({}, {}) pixels relative to {} (shifted UI is a failure)",
                        capture.format.prefix(),
                        comparison.shift_x,
                        comparison.shift_y,
                        reference.format.prefix()
                    ));
                } else if comparison.shifted {
                    errors.push(format!(
                        "{} GUI differs from {} (best relative shift {}x{}, mean {:.3}, changed {:.3}%)",
                        capture.format.prefix(),
                        reference.format.prefix(),
                        comparison.shift_x,
                        comparison.shift_y,
                        comparison.mean_abs_diff,
                        comparison.changed_fraction * 100.0
                    ));
                } else {
                    errors.push(format!(
                        "{} GUI differs from {} (mean {:.3}, changed {:.3}%)",
                        capture.format.prefix(),
                        reference.format.prefix(),
                        comparison.mean_abs_diff,
                        comparison.changed_fraction * 100.0
                    ));
                }
            }
            report.comparisons.push(comparison);
        }
        for capture in &captures {
            report.formats.push(GuiFormatSummary {
                format: capture.format,
                width: capture.width,
                height: capture.height,
                logical_size: capture.logical_size,
            });
        }
        report.group_key = Some(group.key());
    }

    struct GuiCapture {
        format: PluginFormat,
        width: u32,
        height: u32,
        logical_size: (u32, u32),
        rgb: Vec<u8>,
        png: Vec<u8>,
        stable: bool,
    }

    fn capture_editor(
        window_host: &mut WindowHost,
        descriptor: &PluginDescriptor,
        options: &Options,
        probe: &[f32],
    ) -> Result<GuiCapture, String> {
        let mut window =
            NativePluginWindow::open(window_host, descriptor, options.sample_rate, None)
                .map_err(|error| error.to_string())?;
        let mut stable = true;
        let settle_frames = (options.gui_settle_ms / 16).max(1);
        let block_frames = options.block_size.clamp(1, 512);
        let block_samples = block_frames * 2;
        let mut probe_frame = 0_usize;
        for _ in 0..settle_frames {
            if !window.is_open() {
                stable = false;
                break;
            }
            // Keep feeding audio while the editor pumps so meters, scopes, and
            // other visualizers reach a representative live state before the
            // screenshot is captured.
            let mut block = Vec::with_capacity(block_samples);
            for _ in 0..block_samples {
                block.push(probe[probe_frame % probe.len()]);
                probe_frame += 1;
            }
            window
                .process_audio(&block)
                .map_err(|error| error.to_string())?;
            window.pump();
            window_host.pump();
            std::thread::sleep(Duration::from_millis(16));
        }
        let logical_size = window.size();
        let png = window.capture_png().map_err(|error| error.to_string())?;
        drop(window);
        let image = image::load_from_memory(&png)
            .map_err(|error| format!("decode PNG: {error}"))?
            .to_rgb8();
        let (width, height) = image.dimensions();
        if width == 0 || height == 0 {
            return Err("captured image is empty".into());
        }
        Ok(GuiCapture {
            format: descriptor.format,
            width,
            height,
            logical_size,
            rgb: image.into_raw(),
            png,
            stable,
        })
    }

    fn compare_gui(
        reference: &GuiCapture,
        capture: &GuiCapture,
        options: &Options,
    ) -> GuiComparison {
        let size_match = reference.logical_size == capture.logical_size;
        let dimensions_match =
            reference.width == capture.width && reference.height == capture.height;
        let direct = if dimensions_match {
            gui_metrics_at(reference, capture, (0, 0), options.gui_pixel_threshold)
        } else {
            None
        };
        let direct_pass = direct.is_some_and(|metrics| gui_metrics_pass(metrics, options));
        let (best_offset, best_metrics) = if direct_pass || !dimensions_match {
            ((0, 0), direct)
        } else {
            find_best_shift(reference, capture, options)
                .map_or(((0, 0), direct), |(offset, metrics)| {
                    (offset, Some(metrics))
                })
        };
        let (shift_x, shift_y) = best_offset;
        let shifted = shift_x != 0 || shift_y != 0;
        let (mean_abs_diff, changed_fraction, exact_match_fraction, max_channel_diff, coverage) =
            best_metrics.map_or((0.0, 0.0, 0.0, 0, 0.0), |metrics| {
                (
                    metrics.mean_abs_diff,
                    metrics.changed_fraction,
                    metrics.exact_match_fraction,
                    metrics.max_channel_diff,
                    metrics.coverage,
                )
            });
        let content_matches_after_shift = shifted
            && coverage >= 0.98
            && best_metrics.is_some_and(|metrics| gui_metrics_pass(metrics, options));
        // A shifted UI is always a failure: the content may be identical, but
        // the editor is rendering in the wrong place.
        let pass = size_match
            && dimensions_match
            && reference.stable
            && capture.stable
            && !shifted
            && direct_pass;
        let diff_png = dimensions_match
            .then(|| render_gui_diff(reference, capture, best_offset, options.gui_pixel_threshold));
        GuiComparison {
            reference_format: reference.format,
            format: capture.format,
            reference_size: reference.logical_size,
            size: capture.logical_size,
            size_match,
            dimensions_match,
            reference_pixels: (reference.width, reference.height),
            pixels: (capture.width, capture.height),
            mean_abs_diff,
            changed_fraction,
            exact_match_fraction,
            max_channel_diff,
            shift_x,
            shift_y,
            shifted,
            coverage,
            content_matches_after_shift,
            pass,
            diff_png,
            reference_png: Some(reference.png.clone()),
            format_png: Some(capture.png.clone()),
        }
    }

    #[derive(Clone, Copy)]
    struct GuiMetrics {
        mean_abs_diff: f64,
        changed_fraction: f64,
        exact_match_fraction: f64,
        max_channel_diff: u8,
        coverage: f64,
    }

    fn gui_metrics_pass(metrics: GuiMetrics, options: &Options) -> bool {
        metrics.exact_match_fraction >= options.gui_exact_match_fraction
            || (metrics.mean_abs_diff <= options.gui_mean_tolerance
                && metrics.changed_fraction <= options.gui_max_fraction)
    }

    #[allow(clippy::cast_possible_wrap, clippy::cast_sign_loss)]
    fn gui_metrics_at(
        reference: &GuiCapture,
        capture: &GuiCapture,
        (dx, dy): (i32, i32),
        threshold: u8,
    ) -> Option<GuiMetrics> {
        if reference.width != capture.width || reference.height != capture.height {
            return None;
        }
        let width = i32::try_from(reference.width).ok()?;
        let height = i32::try_from(reference.height).ok()?;
        let x_start = (-dx).max(0);
        let x_end = (width - dx).min(width);
        let y_start = (-dy).max(0);
        let y_end = (height - dy).min(height);
        if x_start >= x_end || y_start >= y_end {
            return None;
        }
        let mut sum = 0_u64;
        let mut changed = 0_usize;
        let mut exact = 0_usize;
        let mut max_channel_diff = 0_u8;
        let mut compared = 0_usize;
        for y in y_start..y_end {
            for x in x_start..x_end {
                let reference_index = ((y * width + x) * 3) as usize;
                let capture_index = (((y + dy) * width + (x + dx)) * 3) as usize;
                let red = reference.rgb[reference_index].abs_diff(capture.rgb[capture_index]);
                let green =
                    reference.rgb[reference_index + 1].abs_diff(capture.rgb[capture_index + 1]);
                let blue =
                    reference.rgb[reference_index + 2].abs_diff(capture.rgb[capture_index + 2]);
                sum += u64::from(red) + u64::from(green) + u64::from(blue);
                max_channel_diff = max_channel_diff.max(red).max(green).max(blue);
                if red.max(green).max(blue) > threshold {
                    changed += 1;
                }
                if red == 0 && green == 0 && blue == 0 {
                    exact += 1;
                }
                compared += 1;
            }
        }
        let total = (width * height) as usize;
        Some(GuiMetrics {
            mean_abs_diff: sum as f64 / (compared * 3) as f64,
            changed_fraction: changed as f64 / compared as f64,
            exact_match_fraction: exact as f64 / compared as f64,
            max_channel_diff,
            coverage: compared as f64 / total as f64,
        })
    }

    #[allow(clippy::cast_possible_wrap, clippy::cast_sign_loss)]
    fn render_gui_diff(
        reference: &GuiCapture,
        capture: &GuiCapture,
        (dx, dy): (i32, i32),
        threshold: u8,
    ) -> Vec<u8> {
        let mut image = image::RgbImage::new(reference.width, reference.height);
        let width = i32::try_from(reference.width).unwrap_or(i32::MAX);
        let height = i32::try_from(reference.height).unwrap_or(i32::MAX);
        for y in 0..height {
            for x in 0..width {
                let capture_x = x + dx;
                let capture_y = y + dy;
                let reference_index = ((y * width + x) * 3) as usize;
                let color = if capture_x >= 0
                    && capture_y >= 0
                    && capture_x < width
                    && capture_y < height
                {
                    let capture_index = ((capture_y * width + capture_x) * 3) as usize;
                    let red = reference.rgb[reference_index].abs_diff(capture.rgb[capture_index]);
                    let green =
                        reference.rgb[reference_index + 1].abs_diff(capture.rgb[capture_index + 1]);
                    let blue =
                        reference.rgb[reference_index + 2].abs_diff(capture.rgb[capture_index + 2]);
                    if red.max(green).max(blue) > threshold {
                        [
                            red.saturating_mul(8),
                            green.saturating_mul(8),
                            blue.saturating_mul(8),
                        ]
                    } else {
                        [0, 0, 0]
                    }
                } else {
                    // Red marks pixels outside the translated overlap.
                    [255, 0, 0]
                };
                image.put_pixel(
                    u32::try_from(x).unwrap_or(0),
                    u32::try_from(y).unwrap_or(0),
                    image::Rgb(color),
                );
            }
        }
        encode_png(&image)
    }

    struct GrayThumb {
        data: Vec<u8>,
        width: usize,
        height: usize,
        step: usize,
    }

    fn gray_thumb(capture: &GuiCapture, max_dim: u32) -> GrayThumb {
        let width = capture.width as usize;
        let height = capture.height as usize;
        let max_dim = usize::try_from(max_dim.max(16)).unwrap_or(16);
        let step = width.max(height).div_ceil(max_dim).max(1);
        let thumb_width = (width / step).max(1);
        let thumb_height = (height / step).max(1);
        let mut data = Vec::with_capacity(thumb_width * thumb_height);
        for y in 0..thumb_height {
            for x in 0..thumb_width {
                let source_x = (x * step).min(width - 1);
                let source_y = (y * step).min(height - 1);
                let index = (source_y * width + source_x) * 3;
                let gray = ((u16::from(capture.rgb[index])
                    + u16::from(capture.rgb[index + 1])
                    + u16::from(capture.rgb[index + 2]))
                    / 3) as u8;
                data.push(gray);
            }
        }
        GrayThumb {
            data,
            width: thumb_width,
            height: thumb_height,
            step,
        }
    }

    #[allow(clippy::cast_possible_wrap, clippy::cast_sign_loss)]
    fn best_thumb_shift(
        reference: &GrayThumb,
        capture: &GrayThumb,
        center: (i32, i32),
        radius: (i32, i32),
    ) -> (i32, i32) {
        let score_at = |dx: i32, dy: i32| -> Option<f64> {
            if dx.abs() >= reference.width as i32 || dy.abs() >= reference.height as i32 {
                return None;
            }
            let x_start = (-dx).max(0) as usize;
            let x_end = (reference.width as i32 - dx)
                .min(reference.width as i32)
                .max(0) as usize;
            let y_start = (-dy).max(0) as usize;
            let y_end = (reference.height as i32 - dy)
                .min(reference.height as i32)
                .max(0) as usize;
            if x_start >= x_end || y_start >= y_end {
                return None;
            }
            let compared = (x_end - x_start) * (y_end - y_start);
            if compared * 2 < reference.width * reference.height {
                return None;
            }
            let mut sum = 0_u64;
            for y in y_start..y_end {
                let reference_row = y * reference.width;
                let capture_row = ((y as i32 + dy) as usize) * capture.width;
                for x in x_start..x_end {
                    let rx = reference_row + x;
                    let cx = capture_row + ((x as i32 + dx) as usize);
                    sum += u64::from(reference.data[rx].abs_diff(capture.data[cx]));
                }
            }
            Some(sum as f64 / compared as f64)
        };
        let mut best = center;
        let mut best_score = score_at(center.0, center.1).unwrap_or(f64::INFINITY);
        for dy in center.1 - radius.1..=center.1 + radius.1 {
            for dx in center.0 - radius.0..=center.0 + radius.0 {
                if let Some(score) = score_at(dx, dy)
                    && score < best_score - 1.0e-9
                {
                    best = (dx, dy);
                    best_score = score;
                }
            }
        }
        best
    }

    #[allow(clippy::cast_possible_wrap, clippy::cast_sign_loss)]
    fn find_best_shift(
        reference: &GuiCapture,
        capture: &GuiCapture,
        options: &Options,
    ) -> Option<((i32, i32), GuiMetrics)> {
        if options.gui_shift_search == 0 {
            return None;
        }
        let search = i32::try_from(options.gui_shift_search).unwrap_or(i32::MAX);
        let coarse = gray_thumb(reference, 128);
        let coarse_capture = gray_thumb(capture, 128);
        let coarse_radius = (search / i32::try_from(coarse.step).unwrap_or(1)).clamp(1, 64);
        let (coarse_x, coarse_y) = best_thumb_shift(
            &coarse,
            &coarse_capture,
            (0, 0),
            (coarse_radius, coarse_radius),
        );
        let fine = gray_thumb(reference, 512);
        let fine_capture = gray_thumb(capture, 512);
        let fine_step = i32::try_from(fine.step).unwrap_or(1).max(1);
        let expected = (
            (coarse_x * i32::try_from(coarse.step).unwrap_or(1)) / fine_step,
            (coarse_y * i32::try_from(coarse.step).unwrap_or(1)) / fine_step,
        );
        let fine_radius = ((coarse.step + fine.step).div_ceil(fine.step)).min(8) as i32 + 2;
        let (fine_x, fine_y) =
            best_thumb_shift(&fine, &fine_capture, expected, (fine_radius, fine_radius));
        let base = (fine_x * fine_step, fine_y * fine_step);
        let local = (fine_step.min(2) + 1, fine_step.min(2) + 1);
        let mut best_offset = base;
        let mut best_metrics =
            gui_metrics_at(reference, capture, base, options.gui_pixel_threshold)?;
        for dy in -local.1..=local.1 {
            for dx in -local.0..=local.0 {
                let offset = (base.0 + dx, base.1 + dy);
                if let Some(metrics) =
                    gui_metrics_at(reference, capture, offset, options.gui_pixel_threshold)
                    && metrics.mean_abs_diff < best_metrics.mean_abs_diff
                {
                    best_offset = offset;
                    best_metrics = metrics;
                }
            }
        }
        Some((best_offset, best_metrics))
    }

    fn encode_png(image: &image::RgbImage) -> Vec<u8> {
        let mut bytes = std::io::Cursor::new(Vec::new());
        image
            .write_to(&mut bytes, image::ImageFormat::Png)
            .expect("encoding an in-memory PNG cannot fail");
        bytes.into_inner()
    }

    fn write_group_artifacts(
        group: &Group,
        input: &[f32],
        loaded: &[LoadedFormat],
        gui: &GuiReport,
        options: &Options,
    ) -> Result<ArtifactReport, String> {
        let dir = options.artifacts.join(safe_name(&group.key()));
        std::fs::create_dir_all(&dir)
            .map_err(|error| format!("create {}: {error}", dir.display()))?;
        let mut report = ArtifactReport {
            directory: dir.clone(),
            input_wav: None,
            audio_wavs: Vec::new(),
            screenshots: Vec::new(),
        };
        let input_path = dir.join("input.wav");
        write_wav(&input_path, options.sample_rate, input)?;
        report.input_wav = Some(input_path);

        for format in loaded {
            for (round, output) in format.rounds.iter().enumerate() {
                let path = dir.join(format!(
                    "{}_round{}.wav",
                    format.descriptor.format.prefix(),
                    round + 1
                ));
                write_wav(&path, options.sample_rate, output)?;
                report.audio_wavs.push(path);
            }
        }
        for comparison in &gui.comparisons {
            if let Some(png) = &comparison.reference_png {
                let path = dir.join(format!(
                    "{}_reference.png",
                    comparison.reference_format.prefix()
                ));
                std::fs::write(&path, png)
                    .map_err(|error| format!("write {}: {error}", path.display()))?;
                report.screenshots.push(path);
            }
            if let Some(png) = &comparison.format_png {
                let path = dir.join(format!("{}_candidate.png", comparison.format.prefix()));
                std::fs::write(&path, png)
                    .map_err(|error| format!("write {}: {error}", path.display()))?;
                report.screenshots.push(path);
            }
            if let Some(png) = &comparison.diff_png {
                let path = dir.join(format!(
                    "diff_{}_{}.png",
                    comparison.reference_format.prefix(),
                    comparison.format.prefix()
                ));
                std::fs::write(&path, png)
                    .map_err(|error| format!("write {}: {error}", path.display()))?;
                report.screenshots.push(path);
            }
        }
        Ok(report)
    }

    fn write_wav(path: &Path, sample_rate: u32, samples: &[f32]) -> Result<(), String> {
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Float,
        };
        let mut writer = hound::WavWriter::create(path, spec)
            .map_err(|error| format!("create {}: {error}", path.display()))?;
        for sample in samples {
            writer
                .write_sample(*sample)
                .map_err(|error| format!("write {}: {error}", path.display()))?;
        }
        writer
            .finalize()
            .map_err(|error| format!("finalize {}: {error}", path.display()))
    }

    fn write_report(report: &Report, path: &Path) -> Result<(), String> {
        let bytes = serde_json::to_vec_pretty(report)
            .map_err(|error| format!("serialize report: {error}"))?;
        let temporary = path.with_extension("json.tmp");
        std::fs::write(&temporary, bytes)
            .map_err(|error| format!("write {}: {error}", temporary.display()))?;
        // `rename` does not replace an existing destination on Windows.
        let _ = std::fs::remove_file(path);
        std::fs::rename(&temporary, path)
            .map_err(|error| format!("replace {}: {error}", path.display()))
    }

    #[derive(Serialize)]
    struct Report {
        generated_utc: i64,
        options: ReportOptions,
        scanned_descriptors: usize,
        groups: Vec<serde_json::Value>,
    }

    #[derive(Serialize)]
    struct ReportOptions {
        sample_rate: u32,
        block_size: usize,
        seconds: f64,
        rounds: usize,
        seed: u64,
        audio_tolerance: f64,
        audio_max_tolerance: f64,
        gui_mean_tolerance: f64,
        gui_pixel_threshold: u8,
        gui_max_fraction: f64,
        gui_exact_match_fraction: f64,
        gui_shift_search: u32,
        jobs: usize,
        scan_cache: Option<PathBuf>,
        refresh_scan_cache: bool,
        include_instruments: bool,
        ignore_latency: bool,
        formats: Option<Vec<PluginFormat>>,
    }

    #[derive(Serialize)]
    struct GroupReport {
        name: String,
        vendor: String,
        status: String,
        descriptors: Vec<DescriptorReport>,
        audio: AudioReport,
        gui: GuiReport,
        warnings: Vec<String>,
        errors: Vec<String>,
        artifacts: Option<ArtifactReport>,
    }

    impl GroupReport {
        fn error(group: &Group, error: String) -> Self {
            Self {
                name: group.name.clone(),
                vendor: group.vendor.clone(),
                status: "error".into(),
                descriptors: group
                    .descriptors
                    .iter()
                    .map(DescriptorReport::from_descriptor)
                    .collect(),
                audio: AudioReport::default(),
                gui: GuiReport::default(),
                warnings: Vec::new(),
                errors: vec![error],
                artifacts: None,
            }
        }
    }

    #[derive(Serialize)]
    struct DescriptorReport {
        format: PluginFormat,
        name: String,
        vendor: String,
        uid: String,
        version: String,
        path: PathBuf,
        capabilities: Option<PluginCapabilities>,
        parameter_count: usize,
        latency_samples: u32,
    }

    impl DescriptorReport {
        fn from_descriptor(descriptor: &PluginDescriptor) -> Self {
            Self {
                format: descriptor.format,
                name: descriptor.name.clone(),
                vendor: descriptor.vendor.clone(),
                uid: descriptor.uid.clone(),
                version: descriptor.version.clone(),
                path: descriptor.path.clone(),
                capabilities: None,
                parameter_count: 0,
                latency_samples: 0,
            }
        }
    }

    #[derive(Serialize, Default)]
    struct AudioReport {
        skipped: Option<String>,
        formats: Vec<FormatAudioSummary>,
        comparisons: Vec<AudioComparison>,
    }

    #[derive(Serialize)]
    struct FormatAudioSummary {
        format: PluginFormat,
        latency_samples: u32,
        parameter_count: usize,
        rounds: usize,
        default_rms: f64,
        parameter_mismatches: Vec<String>,
        rms: Vec<f64>,
        errors: Vec<String>,
    }

    #[derive(Serialize)]
    struct AudioComparison {
        reference_format: PluginFormat,
        format: PluginFormat,
        round: usize,
        reference_latency: u32,
        latency: u32,
        latency_mismatch: bool,
        compared_samples: usize,
        max_abs_diff: f64,
        rms_diff: f64,
        reference_rms: f64,
        format_rms: f64,
        pass: bool,
    }

    #[derive(Serialize, Default)]
    struct GuiReport {
        skipped: Option<String>,
        group_key: Option<String>,
        formats: Vec<GuiFormatSummary>,
        comparisons: Vec<GuiComparison>,
    }

    #[derive(Serialize)]
    struct GuiFormatSummary {
        format: PluginFormat,
        width: u32,
        height: u32,
        logical_size: (u32, u32),
    }

    #[derive(Serialize)]
    struct GuiComparison {
        reference_format: PluginFormat,
        format: PluginFormat,
        reference_size: (u32, u32),
        size: (u32, u32),
        size_match: bool,
        dimensions_match: bool,
        reference_pixels: (u32, u32),
        pixels: (u32, u32),
        mean_abs_diff: f64,
        changed_fraction: f64,
        exact_match_fraction: f64,
        max_channel_diff: u8,
        shift_x: i32,
        shift_y: i32,
        shifted: bool,
        coverage: f64,
        content_matches_after_shift: bool,
        pass: bool,
        #[serde(skip)]
        diff_png: Option<Vec<u8>>,
        #[serde(skip)]
        reference_png: Option<Vec<u8>>,
        #[serde(skip)]
        format_png: Option<Vec<u8>>,
    }

    #[derive(Serialize)]
    struct ArtifactReport {
        directory: PathBuf,
        input_wav: Option<PathBuf>,
        audio_wavs: Vec<PathBuf>,
        screenshots: Vec<PathBuf>,
    }
}
