use std::{env, fs, io::Cursor, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let brand = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?).join("../../assets/brand");
    let source = brand.join("warrwallpaper_logo_source.png");
    println!("cargo:rerun-if-changed={}", source.display());
    let logo = image::ImageReader::open(source)?.decode()?.into_rgba8();

    let render = |size| -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let resized =
            image::imageops::resize(&logo, size, size, image::imageops::FilterType::Lanczos3);
        let mut output = Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(resized).write_to(&mut output, image::ImageFormat::Png)?;
        Ok(output.into_inner())
    };

    write_if_changed(brand.join("warrwallpaper_logo_512.png"), &render(512)?)?;
    write_if_changed(brand.join("warrwallpaper_tray.png"), &render(32)?)?;
    let mut directory = ico::IconDir::new(ico::ResourceType::Icon);
    for size in [16, 24, 32, 48, 64, 256] {
        let icon_image = ico::IconImage::read_png(Cursor::new(render(size)?))?;
        directory.add_entry(ico::IconDirEntry::encode(&icon_image)?);
    }
    let mut icon = Vec::new();
    directory.write(&mut icon)?;
    write_if_changed(brand.join("warrwallpaper_app.ico"), &icon)?;
    Ok(())
}

fn write_if_changed(path: PathBuf, bytes: &[u8]) -> std::io::Result<()> {
    if fs::read(&path).ok().as_deref() != Some(bytes) {
        fs::write(path, bytes)?;
    }
    Ok(())
}
