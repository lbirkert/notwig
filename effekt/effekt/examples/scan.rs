//! Scan the host's standard plugin locations and print what was found.
//!
//! Run with:
//!   cargo run -p effekt --example scan

use effekt::core::scanner::PluginScanner;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut found = 0usize;

    #[cfg(feature = "clap")]
    {
        found += print_scan("CLAP", &effekt::clap::ClapScanner::new().scan()?);
    }
    #[cfg(feature = "vst3")]
    {
        found += print_scan("VST3", &effekt::vst3::Vst3Scanner::new().scan()?);
    }
    #[cfg(feature = "vst2")]
    {
        found += print_scan("VST2", &effekt::vst2::Vst2Scanner::new().scan()?);
    }
    #[cfg(feature = "lv2")]
    {
        found += print_scan("LV2", &effekt::lv2::Lv2Scanner::new().scan()?);
    }
    #[cfg(all(feature = "au", target_vendor = "apple"))]
    {
        found += print_scan("AU", &effekt::au::AuScanner::new().scan()?);
    }
    #[cfg(all(feature = "au3", target_vendor = "apple"))]
    {
        found += print_scan("AU3", &effekt::au3::Au3Scanner::new().scan()?);
    }

    println!("{found} plugin descriptor(s)");
    Ok(())
}

fn print_scan(format: &str, plugins: &[effekt::core::PluginInfo]) -> usize {
    for plugin in plugins {
        println!(
            "{format:4}  {:<28} {:<28} {}",
            plugin.vendor,
            plugin.name,
            plugin.path.display()
        );
    }
    plugins.len()
}
