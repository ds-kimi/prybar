//! Which mip levels of a file can become a GPU texture.

use prybar_vtf::Image;

/// The levels up to the first the GPU would refuse: a VTF header may
/// claim more mips than its size has, and one refused texture spoils
/// every frame of the model. Empty when not even the first will do.
pub fn usable(levels: &[Image], max: u32) -> &[Image] {
    let Some(top) = levels.first() else {
        return levels;
    };
    let side = top.width.max(top.height);
    let sound = |(i, l): (usize, &Image)| {
        let halved = |s: u32| s.checked_shr(i as u32).unwrap_or(0).max(1);
        let bytes = l.width as usize * l.height as usize * 4;
        (l.width, l.height) == (halved(top.width), halved(top.height))
            && side.checked_shr(i as u32).unwrap_or(0) > 0
            && bytes == l.rgba.len()
    };
    if side > max || top.width.min(top.height) == 0 {
        return &[];
    }
    let n = levels.iter().enumerate().take_while(|l| sound(*l)).count();
    &levels[..n]
}

#[cfg(test)]
#[test]
fn only_levels_the_gpu_takes_are_kept() {
    let img = |width: u32, height: u32| Image {
        width,
        height,
        rgba: vec![0; (width * height * 4) as usize],
    };
    let chain = [img(4, 2), img(2, 1), img(1, 1), img(1, 1), img(1, 1)];
    assert_eq!(usable(&chain, 8).len(), 3, "nothing after 1x1");
    assert!(usable(&chain, 2).is_empty(), "larger than the GPU takes");
    assert!(usable(&[img(0, 4)], 8).is_empty());
    assert_eq!(usable(&[img(4, 4), img(1, 1)], 8).len(), 1);
    let mut short = img(4, 4);
    short.rgba.pop();
    assert!(usable(&[short], 8).is_empty());
}
