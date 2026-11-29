//! Scan the host's standard plugin locations and print what was found.
//!
//! Run with:
//!   cargo run -p notwig-rack --example scan

use notwig_rack::core::scanner::PluginScanner;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut found = 0usize;

    #[cfg(feature = "clap")]
    {
        found += print_scan("CLAP", &notwig_rack::clap::ClapScanner::new().scan()?);
    }
    #[cfg(feature = "vst3")]
    {
        found += print_scan("VST3", &notwig_rack::vst3::Vst3Scanner::new().scan()?);
    }
    #[cfg(feature = "vst2")]
    {
        found += print_scan("VST2", &notwig_rack::vst2::Vst2Scanner::new().scan()?);
    }
    #[cfg(feature = "lv2")]
    {
        found += print_scan("LV2", &notwig_rack::lv2::Lv2Scanner::new().scan()?);
    }
    #[cfg(all(feature = "au", target_vendor = "apple"))]
    {
        found += print_scan("AU", &notwig_rack::au::AuScanner::new().scan()?);
    }
    #[cfg(all(feature = "au3", target_vendor = "apple"))]
    {
        found += print_scan("AU3", &notwig_rack::au3::Au3Scanner::new().scan()?);
    }

    println!("{found} plugin descriptor(s)");
    Ok(())
}

fn print_scan(format: &str, plugins: &[notwig_rack::core::PluginInfo]) -> usize {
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
