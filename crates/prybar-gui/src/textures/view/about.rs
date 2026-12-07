//! What each texture control does, for its tooltip.

pub fn texture(id: &str) -> &'static str {
    match id {
        "pb-tex-mip-prev" => "Show a larger mip level",
        "pb-tex-mip-next" => "Show a smaller mip level, as the game uses at a distance",
        "pb-tex-fit" => "Fit the whole texture in view again",
        "pb-tex-ch-r" => "Show or hide the red channel; one channel alone shows as grey",
        "pb-tex-ch-g" => "Show or hide the green channel; one channel alone shows as grey",
        "pb-tex-ch-b" => "Show or hide the blue channel; one channel alone shows as grey",
        "pb-tex-ch-a" => "Show or hide alpha, where masks and cutouts live",
        _ if id.starts_with("pb-tex-ed-") || id.starts_with("pb-tex-side-") => {
            crate::textures::editor::flag_tip(id)
        }
        _ => "Change how the texture is shown",
    }
}
