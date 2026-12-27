use image::codecs::ico::{IcoEncoder, IcoFrame};
use image::{DynamicImage, ExtendedColorType, ImageDecoder, imageops};
use std::hash::{DefaultHasher, Hasher};
use std::path::{Path, PathBuf};
use std::{fs, io};

// Square logos declared by the game's MicrosoftGame.Config, largest first.
const SOURCES: &[&str] = &[
    "xbs_logo_480.png",
    "xbs_logo_150.png",
    "xbs_logo_44.png",
    "xbs_logo_store.png",
];
const SIZES: &[u32] = &[16, 24, 32, 48, 64, 128, 256];

pub fn prepare(game: &Path, data: &Path) -> io::Result<PathBuf> {
    let logo = SOURCES
        .iter()
        .find_map(|name| {
            let decoder = image::codecs::png::PngDecoder::new(io::BufReader::new(
                fs::File::open(game.join(name)).ok()?,
            ))
            .ok()?;
            let (w, h) = decoder.dimensions();
            if w != h || w == 0 || w > 2048 {
                return None;
            }
            Some(DynamicImage::from_decoder(decoder).ok()?.into_rgba8())
        })
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "xbs_logo_{480,150,44,store}.png",
            )
        })?;

    let frames = SIZES
        .iter()
        .map(|&size| {
            let pixels = imageops::resize(&logo, size, size, imageops::FilterType::Lanczos3);
            IcoFrame::as_png(&pixels, size, size, ExtendedColorType::Rgba8)
        })
        .collect::<Result<Vec<_>, _>>()
        .map_err(io::Error::other)?;
    let mut bytes = Vec::new();
    IcoEncoder::new(&mut bytes)
        .encode_images(&frames)
        .map_err(io::Error::other)?;

    // A different logo gets a fresh Explorer cache key. Never write into the game folder.
    let mut hash = DefaultHasher::new();
    hash.write(&bytes);
    let path = data.join(format!("gta6-{:016x}.ico", hash.finish()));
    fs::create_dir_all(data)?;
    if fs::read(&path).ok().as_ref() != Some(&bytes) {
        fs::write(&path, bytes)?;
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    #[test]
    fn rebuild_uses_selected_game_and_keeps_existing_icons_on_failure() {
        let root = std::env::temp_dir().join(format!(
            "vp-icon-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let data = root.join("phone");
        let a = root.join("游戏 A");
        let b = root.join("Game B");
        fs::create_dir_all(&a).unwrap();
        fs::create_dir_all(&b).unwrap();
        let red = Rgba([255u8, 0, 0, 255]);
        let blue = Rgba([0u8, 0, 255, 255]);
        RgbaImage::from_pixel(480, 480, red)
            .save(a.join(SOURCES[0]))
            .unwrap();
        RgbaImage::from_pixel(44, 44, blue)
            .save(a.join(SOURCES[2]))
            .unwrap();
        let first = prepare(&a, &data).unwrap();
        let bytes = fs::read(&first).unwrap();
        assert_eq!(&bytes[..6], &[0, 0, 1, 0, 7, 0]);
        for (i, &size) in SIZES.iter().enumerate() {
            assert_eq!(bytes[6 + i * 16], size as u8);
        }
        assert_eq!(
            image::open(&first).unwrap().into_rgba8().get_pixel(0, 0),
            &red
        );
        fs::write(b.join(SOURCES[0]), b"invalid").unwrap();
        assert!(prepare(&b, &data).is_err());
        RgbaImage::from_pixel(150, 150, blue)
            .save(b.join(SOURCES[1]))
            .unwrap();
        let second = prepare(&b, &data).unwrap();
        assert_ne!(first, second);
        assert_eq!(
            image::open(&second).unwrap().into_rgba8().get_pixel(0, 0),
            &blue
        );
        assert_eq!(fs::read(first).unwrap(), bytes);
        fs::remove_dir_all(root).unwrap();
    }
}
