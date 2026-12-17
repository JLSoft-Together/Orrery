pub fn bundled_files(id: &str) -> &'static [&'static [u8]] {
    match id {
        "cascadia-code" => &[
            include_bytes!("../../../../assets/fonts/cascadia-code.ttf"),
        ],
        "jetbrains-mono" => &[
            include_bytes!("../../../../assets/fonts/jetbrains-mono.ttf"),
        ],
        "google-sans-code" => &[
            include_bytes!("../../../../assets/fonts/google-sans-code.ttf"),
        ],
        "fira-code" => &[
            include_bytes!("../../../../assets/fonts/fira-code.ttf"),
        ],
        "source-code-pro" => &[
            include_bytes!("../../../../assets/fonts/source-code-pro.ttf"),
        ],
        "ibm-plex-mono" => &[
            include_bytes!("../../../../assets/fonts/ibm-plex-mono-regular.ttf"),
            include_bytes!("../../../../assets/fonts/ibm-plex-mono-medium.ttf"),
            include_bytes!("../../../../assets/fonts/ibm-plex-mono-semibold.ttf"),
        ],
        "roboto-mono" => &[
            include_bytes!("../../../../assets/fonts/roboto-mono.ttf"),
        ],
        "geist-mono" => &[
            include_bytes!("../../../../assets/fonts/geist-mono.ttf"),
        ],
        "ubuntu-mono" => &[
            include_bytes!("../../../../assets/fonts/ubuntu-mono-regular.ttf"),
            include_bytes!("../../../../assets/fonts/ubuntu-mono-bold.ttf"),
        ],
        "inconsolata" => &[
            include_bytes!("../../../../assets/fonts/inconsolata.ttf"),
        ],
        "google-sans-flex" => &[
            include_bytes!("../../../../assets/fonts/google-sans-flex.ttf"),
        ],
        "inter" => &[
            include_bytes!("../../../../assets/fonts/inter.ttf"),
        ],
        "roboto" => &[
            include_bytes!("../../../../assets/fonts/roboto.ttf"),
        ],
        "ibm-plex-sans" => &[
            include_bytes!("../../../../assets/fonts/ibm-plex-sans.ttf"),
        ],
        "source-sans-3" => &[
            include_bytes!("../../../../assets/fonts/source-sans-3.ttf"),
        ],
        "manrope" => &[
            include_bytes!("../../../../assets/fonts/manrope.ttf"),
        ],
        "noto-sans" => &[
            include_bytes!("../../../../assets/fonts/noto-sans.ttf"),
        ],
        "open-sans" => &[
            include_bytes!("../../../../assets/fonts/open-sans.ttf"),
        ],
        "be-vietnam-pro" => &[
            include_bytes!("../../../../assets/fonts/be-vietnam-pro-regular.ttf"),
            include_bytes!("../../../../assets/fonts/be-vietnam-pro-medium.ttf"),
            include_bytes!("../../../../assets/fonts/be-vietnam-pro-semibold.ttf"),
            include_bytes!("../../../../assets/fonts/be-vietnam-pro-bold.ttf"),
        ],
        "geist" => &[
            include_bytes!("../../../../assets/fonts/geist.ttf"),
        ],
        _ => &[],
    }
}
