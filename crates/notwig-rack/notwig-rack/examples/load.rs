//! Load the first VST3 plugin found and print its metadata.
//!
//! Run with:
//!   cargo run -p notwig-rack --example load

use notwig_rack::core::{BusLayout, PluginCore, PluginScanner};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "vst3")]
    {
        let scanner = notwig_rack::vst3::Vst3Scanner::new();
        let Some(info) = scanner.scan()?.into_iter().next() else {
            println!("no VST3 plugins found");
            return Ok(());
        };
        let mut plugin = scanner.load(&info)?;
        println!(
            "{} by {}: {} parameter(s), layouts {:?}",
            info.name,
            info.vendor,
            plugin.parameter_count(),
            plugin.supported_layouts()
        );
        plugin.activate(BusLayout::stereo(), 48_000.0, 512)?;
        println!("activated stereo at 48 kHz / 512 frames");
        Ok(())
    }
    #[cfg(not(feature = "vst3"))]
    {
        println!("this example needs the vst3 feature");
        Ok(())
    }
}
