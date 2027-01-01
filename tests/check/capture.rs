use bevy::prelude::Image;
use std::{fs, io::Write as _, path::Path};
pub(super) fn write_ppm(path: &Path, image: &Image) {
    let width = image.width();
    let height = image.height();
    let Some(data) = image.data.as_deref() else {
        return;
    };
    let mut out = Vec::with_capacity(32 + (width * height * 3) as usize);
    let _ = write!(&mut out, "P6\n{width} {height}\n255\n");
    for px in data.as_chunks::<4>().0 {
        out.extend_from_slice(&px[..3]);
    }
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(path, out).expect("write capture");
}
