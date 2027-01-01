use super::*;
use std::fs;

#[test]
fn explicit_selection_and_installed_fallback() {
    assert_eq!(VisualProfile::default(), VisualProfile::Gold);
    assert!("enhanced".parse::<VisualProfile>().is_err());
    let gold = Visuals::load("gold".parse().unwrap(), Path::new("/no/such/pack")).unwrap();
    assert!(gold.for_set(0).is_none());
}

#[test]
#[ignore = "Cozy reference artwork"]
fn visual_installed_artwork() {
    let pack = Visuals::load(VisualProfile::Cozy, Path::new("visuals/cozy")).unwrap();
    assert_eq!(pack.profile(), VisualProfile::Cozy);
    for set in [1, 2] {
        assert!(pack.for_set(set).is_none());
    }
    let pack = pack.for_set(0).unwrap();
    let node = Node::default();
    for g in 0..23 {
        assert_eq!(pack.ground(g).is_some(), !matches!(g, 5 | 6 | 0x13));
    }
    let mut terrain = BTreeSet::new();
    for (_, raw) in GREENLAND {
        let t = pack.ground(raw).unwrap();
        assert_eq!(
            t.origin,
            if raw == 17 {
                Origin::Placeholder
            } else {
                Origin::Independent
            }
        );
        assert!(terrain.insert(&t.levels[3].pixels));
        if raw == FLOWER_MEADOW {
            assert!(std::ptr::eq(
                pack.base(raw).unwrap(),
                pack.ground(8).unwrap()
            ));
            assert!(std::ptr::eq(pack.detail(raw).unwrap(), t));
        }
        if let Some(dir) = std::env::var_os("S2_VISUAL_LEVELS") {
            let path = Path::new(&dir).join(format!("terrain-{raw:02x}.png"));
            let level = &t.levels[3];
            let mut png = png::Encoder::new(
                File::create_new(path).unwrap(),
                level.w as u32,
                (level.pixels.len() / level.w) as u32,
            );
            png.set_color(png::ColorType::Rgb);
            let bytes: Vec<u8> = level
                .pixels
                .iter()
                .enumerate()
                .flat_map(|(i, &pixel)| {
                    let base = &pack.base(raw).unwrap().levels[3];
                    let j =
                        i / level.w % (base.pixels.len() / base.w) * base.w + i % level.w % base.w;
                    let [_, r, g, b] = over(pixel, base.pixels[j]).to_be_bytes();
                    [r, g, b]
                })
                .collect();
            png.write_header()
                .unwrap()
                .write_image_data(&bytes)
                .unwrap();
        }
        for (z, l) in crate::render::Zoom::ALL.into_iter().zip(&t.levels) {
            assert_eq!(l.w, WIDTH * t.span * usize::from(u16::from(z)) / 100);
        }
    }
    let mut samples = 0;
    for role in vegetation::roles() {
        let strip = &pack.plants[&role.word];
        assert_eq!(strip.origin, Origin::Independent);
        assert!(strip.embedded_shadow);
        assert_eq!(strip.frames, role.count, "{}", role.name);
        for (i, obj) in role.objects().enumerate() {
            for (zoom, expected) in strip.cells[i].iter().enumerate() {
                let (level, own) = pack.sprite(obj, 0, node, zoom).unwrap();
                assert!(own && std::ptr::eq(level, expected));
            }
        }
        for row in strip.cells.chunks(strip.frames) {
            let distinct: BTreeSet<_> = row.iter().map(|levels| &levels[3].pixels).collect();
            assert_eq!(distinct.len(), row.len(), "{}", role.name);
            if role.animated() {
                fn root(l: &Level) -> &[u32] {
                    let i = l.anchor[1] as usize * l.w + l.anchor[0] as usize;
                    &l.pixels[i - 2..i + 3]
                }
                for pair in row.windows(2) {
                    assert_eq!(root(&pair[0][3]), root(&pair[1][3]), "{}", role.name);
                }
            }
        }
        samples += strip
            .cells
            .iter()
            .flatten()
            .map(|l| l.pixels.len() + l.mask.len())
            .sum::<usize>();
    }
    eprintln!(
        "{} vegetation strips, {samples} cached samples",
        pack.plants.len()
    );
    assert_eq!(pack.plants[&0xc5f0].image, "vegetation/blossom.png");
    assert_eq!(pack.plants[&0xc5c0].image, "vegetation/sapling.png");
    assert_eq!(pack.plants[&0xc5c8].image, "vegetation/felling.png");
    assert_eq!(pack.plants[&0xc4b0].image, "vegetation/oak-mature.png");
    for obj in [
        0xc540, 0xc578, 0xc670, 0xc815, 0xc821, 0xc832, 0xd42f, 0xd7b0, 0xcc00, 0xcd07, 0xce06,
        0xcf06, 0,
    ] {
        assert!(pack.sprite(obj, 0, node, 3).is_none());
    }
    for (i, z) in crate::render::Zoom::ALL.into_iter().enumerate() {
        let mut frames = BTreeSet::new();
        for phase in 0..8 {
            let (level, embedded) = pack.sprite(0xc5f0, phase, node, i).unwrap();
            assert!(embedded);
            let pixels = &level.pixels;
            assert!(pixels.iter().any(|c| (1..255).contains(&(c >> 24))));
            assert!(frames.insert(pixels));
            if let Some(dir) = std::env::var_os("S2_VISUAL_LEVELS") {
                let w = level.w;
                let path = Path::new(&dir).join(format!("level-{}-{phase}.png", u16::from(z)));
                let mut png = png::Encoder::new(
                    File::create_new(path).unwrap(),
                    w as u32,
                    (pixels.len() / w) as u32,
                );
                png.set_color(png::ColorType::Rgba);
                let bytes: Vec<u8> = pixels
                    .iter()
                    .flat_map(|c| {
                        let [a, r, g, b] = c.to_be_bytes();
                        let straight = |v| {
                            ((u32::from(v) * 255 + u32::from(a) / 2) / u32::from(a.max(1))) as u8
                        };
                        [straight(r), straight(g), straight(b), a]
                    })
                    .collect();
                png.write_header()
                    .unwrap()
                    .write_image_data(&bytes)
                    .unwrap();
            }
        }
        let first = frames.first().unwrap();
        if i >= 3 {
            assert!(first.iter().collect::<BTreeSet<_>>().len() > 127);
        }
    }
}

#[test]
#[ignore = "Cozy reference artwork"]
fn visual_granite_has_stable_rows_and_individual_shadows() {
    let visuals = Visuals::load(VisualProfile::Cozy, Path::new("visuals/cozy")).unwrap();
    let pack = visuals.for_set(0).unwrap();
    let mut sprites = BTreeSet::new();
    let mut shadows = BTreeSet::new();
    for (word, role) in GRANITE {
        let strip = &pack.granite[&word];
        assert_eq!((strip.frames, strip.variants), (6, 4));
        assert_eq!(strip.origin, Origin::Independent);
        assert!(strip.embedded_shadow);
        for row in strip.cells.as_chunks::<6>().0 {
            let mut last = 0;
            for levels in row {
                let picture = &levels[5];
                assert!(sprites.insert(&picture.pixels), "{role}");
                let solid = picture.pixels.iter().filter(|&&c| c >> 24 > 200).count();
                assert!(solid > last, "{role}");
                last = solid;
                let mask: Vec<_> = picture
                    .pixels
                    .iter()
                    .enumerate()
                    .filter_map(|(i, &pixel)| {
                        let a = pixel >> 24;
                        ((1..=125).contains(&a) && pixel & 0xffffff == scale(0x37264e, a))
                            .then_some((i, a))
                    })
                    .collect();
                assert!(!mask.is_empty() && shadows.insert(mask));
            }
        }
        let mut rows = BTreeSet::new();
        for x in 0..32 {
            let node = Node { x, y: 7 };
            let first = pack.sprite(word | 1, 0, node, 3).unwrap().0;
            let row = strip
                .cells
                .as_chunks::<6>()
                .0
                .iter()
                .position(|r| std::ptr::eq(first, &r[0][3]))
                .unwrap();
            rows.insert(row);
            for amount in 1..=6 {
                for (zoom, expected) in strip.cells[row * 6 + amount - 1].iter().enumerate() {
                    let (level, own) = pack.sprite(word | amount as u16, 255, node, zoom).unwrap();
                    assert!(own && std::ptr::eq(level, expected));
                    assert_eq!(level.anchor, strip.cells[0][zoom].anchor);
                }
            }
        }
        assert_eq!(rows.len(), 4);
    }
    assert_eq!((sprites.len(), shadows.len()), (48, 48));
}

#[test]
fn signed_anchor_alpha_and_frame_boundaries() {
    let image = Image {
        w: 4,
        h: 1,
        rgba: vec![[255, 0, 0, 0], [0, 0, 0, 255], [45, 62, 81, 255], [0; 4]],
    };
    let mut r: Resource =
        toml::from_str("id='tree'\nimage='a.png'\nframes=2\nanchor=[-2,3]").unwrap();
    let frames = image.frames(&r, None, &mut { MAX_SPRITE_SAMPLES }).unwrap();
    assert_eq!(frames.cells[0][3].anchor, [-2, 3]);
    assert_eq!(frames.cells[0][3].pixels, [0, 0xff000000]);
    assert_eq!(frames.cells[1][3].pixels, [0xff2d3e51, 0]);
    assert_eq!(frames.cells[0][1].pixels, [0x80000000]);
    r.anchor = Some([0, i32::MIN]);
    assert!(image.frames(&r, None, &mut { MAX_SPRITE_SAMPLES }).is_err());
}

#[test]
fn full_color_alpha_mask_and_density() {
    // An invisible red neighbor must not bleed into a blue edge.
    let image = Image {
        w: 2,
        h: 1,
        rgba: vec![[255, 0, 0, 0], [0, 0, 255, 255]],
    };
    let mask = Image {
        w: 2,
        h: 1,
        rgba: vec![[0; 4], [128, 0, 0, 255]],
    };
    let mut resource: Resource =
        toml::from_str("id='tree'\nimage='a.png'\nsize=[1,1]\nanchor=[0,0]").unwrap();
    let cells = image
        .frames(&resource, Some(&mask), &mut { MAX_SPRITE_SAMPLES })
        .unwrap()
        .cells;
    assert_eq!(cells[0][3].pixels, [0x80000080]);
    assert_eq!(cells[0][3].tinted(0, 0xff0000), 0x80400040);
    assert_eq!(cells[0][5].pixels, [0, 0xff0000ff, 0, 0xff0000ff]);
    assert_eq!(over(0x80000080, 0xffff0000), 0xff7f0080);
    for a in 0..=255 {
        for c in 0..=255 {
            let p = scale(0x01010101 * c, a);
            assert_eq!(p, ((a * c + 127) / 255) * 0x01010101);
        }
    }
    resource.size = None;
    resource.density = Some(0);
    assert!(image
        .frames(&resource, None, &mut { MAX_SPRITE_SAMPLES })
        .is_err());
    let image = Image {
        w: 64,
        h: 64,
        rgba: (0..4096)
            .map(|i| [(i / 256) as u8, i as u8, 17, 255])
            .collect(),
    };
    assert!(image
        .frames(&resource, Some(&mask), &mut { MAX_SPRITE_SAMPLES })
        .is_err());
    resource.anchor = Some([0, 8]);
    for d in [1, 2, 4] {
        resource.density = Some(d);
        let frame = &image
            .frames(&resource, None, &mut { MAX_SPRITE_SAMPLES })
            .unwrap()
            .cells[0][3];
        assert_eq!(frame.w, 64 / d);
        assert!(frame.pixels.iter().collect::<BTreeSet<_>>().len() > 127);
    }
}

#[test]
fn reject_invalid_and_escaping_packs() {
    let dir = std::env::temp_dir().join(format!("coloniae-visual-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let mut png = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png, 1, 1);
        encoder.set_color(png::ColorType::Rgba);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&[40, 50, 60, 127])
            .unwrap();
    }
    fs::write(dir.join("alpha.png"), png).unwrap();
    fs::write(dir.join("broken.png"), b"not a PNG").unwrap();
    fs::write(dir.join("huge.png"), vec![0; MAX_INPUT + 1]).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&dir, dir.join("outside")).unwrap();
    let header = "schema=1\nid='cozy'\n";
    let load = |s: &str| {
        fs::write(dir.join("profile.toml"), s).unwrap();
        Visuals::load(VisualProfile::Cozy, &dir)
    };
    assert!(load(header).unwrap().for_set(0).is_none());
    assert!(load(header).unwrap().hud.is_none());
    // Both bindings are optional, but a declared atlas must have the
    // specified shape and a consistent origin wherever it is reused.
    let roads = format!("{header}[roads]\ngreenland='art'\n");
    fs::create_dir(dir.join("art")).unwrap();
    for d in 1..=3 {
        let name = format!("roads-{d}x.png");
        fs::copy(
            Path::new("visuals/cozy/construction").join(&name),
            dir.join("art").join(name),
        )
        .unwrap();
    }
    let only = load(&roads).unwrap();
    assert!(only.hud.is_none());
    assert!(only.for_set(0).unwrap().roads.is_some());
    assert!(only.for_set(1).is_none() && only.for_set(2).is_none());
    let reused = format!("{roads}[[resource]]\nid='greenland.oak.mature'\nimage='art/roads-1x.png'\nanchor=[32,32]\n");
    assert!(load(&reused).is_ok());
    let err = load(&format!("{reused}origin='gold'")).err().unwrap();
    assert!(
        err.to_string()
            .contains("conflicting origins for art/roads-1x.png"),
        "{err}"
    );
    fs::copy(dir.join("alpha.png"), dir.join("art/roads-2x.png")).unwrap();
    let err = load(&roads).err().unwrap();
    assert!(
        err.to_string()
            .contains("art/roads-2x.png: expected 128x128"),
        "{err}"
    );
    let incomplete =
        format!("{header}[hud]\ndirectory='hud'\nfont='face.ttf'\nwindow_icons='actions'");
    assert!(load(&incomplete)
        .err()
        .unwrap()
        .to_string()
        .contains("requires the inventory"));
    fs::create_dir(dir.join("hud")).unwrap();
    fs::copy(dir.join("alpha.png"), dir.join("hud/corner-top-left.png")).unwrap();
    for (directory, message) in [
        ("../hud", "relative"),
        ("outside", "outside/"),
        ("hud", "332x273"),
    ] {
        let err = load(&format!(
            "{header}[hud]\ndirectory='{directory}'\nfont='face.ttf'"
        ))
        .err()
        .unwrap();
        assert!(err.to_string().contains(message), "{err}");
    }
    for (s, msg) in [
        ("schema=2\nid='cozy'", "unsupported"),
        ("schema=1\nid='cozy'\nrecipe=1", "unknown field"),
        ("schema=1\nid='cozy'\nid='cozy'", "duplicate"),
    ] {
        assert!(load(s).err().unwrap().to_string().contains(msg));
    }
    let tree = "[[resource]]\nid='greenland.oak.mature'\nanchor=[0,0]\n";
    for (path, msg) in [
        ("missing.png", "missing.png"),
        ("broken.png", "invalid PNG"),
        ("sprite.jpg", "unsupported image format"),
        ("huge.png", "exceeds"),
        ("/foo.png", "relative"),
        ("../foo.png", "relative"),
        ("a/../foo.png", "relative"),
        ("outside/foo.png", "outside/foo.png"),
    ] {
        let err = load(&format!("{header}{tree}image='{path}'"))
            .err()
            .unwrap();
        assert!(err.to_string().contains(msg), "{err}");
    }
    assert!(read(&directory(&dir).unwrap(), "outside/alpha.png", 1024).is_err());
    for (id, extra, msg) in [
        ("greenland.stone.chips", "variants=2", "one fixed variant"),
        ("greenland.skeleton.small", "frames=2", "frames"),
        ("winterland.stone.unknown", "", "unknown visual resource"),
        ("greenland.granite.spire", "", "frames"),
        ("greenland.granite.single", "frames=5", "frames"),
        ("wasteland.oak.mature", "", "unknown visual resource"),
        ("winterland.granite.mine", "", "unknown visual resource"),
        ("greenland.meadow", "", "dimensions"),
        ("greenland.oak.mature", "anchor=[99,99]", "anchor"),
        ("greenland.oak.mature", "anchor=[0,0]\nframes=2", "frames"),
        ("greenland.oak.mature", "anchor=[0,0]\nframes=0", "frames"),
    ] {
        let err = load(&format!(
            "{header}[[resource]]\nid='{id}'\nimage='alpha.png'\n{extra}"
        ))
        .err()
        .unwrap();
        assert!(err.to_string().contains(msg), "{err}");
    }
    // A six-cell, granite-only pack. The full deposit starts at
    // the rightmost cell and visits every cell as the quarry works.
    let mut strip = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut strip, 6, 1);
        encoder.set_color(png::ColorType::Rgb);
        let pixels: Vec<_> = (1..=6).flat_map(|size| [size, 0, 0]).collect();
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&pixels)
            .unwrap();
    }
    fs::write(dir.join("stones.png"), strip).unwrap();
    let granite = load(&format!("{header}[[resource]]\nid='greenland.granite.spire'\nimage='stones.png'\nframes=6\nanchor=[0,0]")).unwrap().for_set(0).unwrap();
    for size in 1..=6 {
        let shape = granite
            .sprite(0xcd00 | size, 7, Node::default(), 3)
            .unwrap()
            .0;
        assert_eq!(shape.pixels[0], 0xff000000 | (u32::from(size) << 16));
    }
    for object in [0xcc06, 0xcd00, 0xcd07, 0xc4b0] {
        assert!(granite.sprite(object, 0, Node::default(), 3).is_none());
    }
    // Independent namespaces, with no inheritance from another set.
    let mut manifest = String::from(header);
    for (set, family) in [
        ("greenland", "single"),
        ("wasteland", "spire"),
        ("winterland", "single"),
    ] {
        manifest.push_str(&format!("[[resource]]\nid='{set}.granite.{family}'\nimage='stones.png'\nframes=6\nanchor=[0,0]\n"));
    }
    manifest
        .push_str("[[resource]]\nid='winterland.stone.coastal'\nimage='alpha.png'\nanchor=[0,0]\n");
    let packs = load(&manifest).unwrap();
    for set in 0..3 {
        let pack = packs.for_set(set).unwrap();
        assert_eq!(
            pack.sprite(0xc80b, 0, Node::default(), 3).is_some(),
            set == 2
        );
        for (word, _) in GRANITE {
            for amount in 1..=6 {
                assert_eq!(
                    pack.sprite(word | amount, 0, Node::default(), 3).is_some(),
                    (word == 0xcd00) == (set == 1)
                );
            }
        }
    }
    assert!(packs.for_set(3).is_none());
    let def = format!("{tree}image='alpha.png'\n");
    for extra in [
        "density=0",
        "span=2",
        "player_mask='stones.png'",
        "variants=0",
        "variants=5",
        "size=[1,0]",
        "size=[1,1]\ndensity=2",
    ] {
        assert!(load(&format!("{header}{def}{extra}")).is_err());
    }
    let pack = load(&format!("{header}{def}")).unwrap().for_set(0).unwrap();
    assert!(load(&format!("{header}{def}{def}"))
        .err()
        .unwrap()
        .to_string()
        .contains("conflicting"));
    fs::remove_dir_all(&dir).unwrap();
    assert!(
        pack.ground(8).is_none()
            && pack.sprite(0xc4b7, 5, Node::default(), 3).unwrap().0.pixels == [0x7f14191e]
    );
}

#[test]
#[ignore = "optional private 1254-square master and unused output files"]
fn visual_master_roundtrip() {
    let Some(dir) = std::env::var_os("S2_VISUAL_MASTER_DIR") else {
        return;
    };
    let root = directory(Path::new(&dir)).unwrap();
    let mut budget = MAX_PIXELS;
    let master = Image::open(&root, "master.png", &mut budget).unwrap();
    assert_eq!((master.w, master.h), (1254, 1254));
    let r: Resource = toml::from_str(
        "id='greenland.oak.mature'\nimage='master.png'\nsize=[54,57]\nanchor=[25,53]",
    )
    .unwrap();
    let strip = master
        .frames(&r, None, &mut { MAX_SPRITE_SAMPLES })
        .unwrap();
    let native = &strip.cells[0][3];
    let detail = &strip.cells[0][5];
    assert_eq!(
        (native.w, native.anchor, native.pixels.len()),
        (54, [25, 53], 54 * 57)
    );
    assert_eq!(
        (detail.w, detail.anchor, detail.pixels.len()),
        (108, [50, 106], 108 * 114)
    );
    assert!(
        detail.pixels.iter().collect::<BTreeSet<_>>().len()
            > native.pixels.iter().collect::<BTreeSet<_>>().len()
    );
    let file = File::create_new(Path::new(&dir).join("decoded.png")).unwrap();
    let mut png = png::Encoder::new(file, 1254, 1254);
    png.set_color(png::ColorType::Rgba);
    png.write_header()
        .unwrap()
        .write_image_data(master.rgba.as_flattened())
        .unwrap();
    let copy = Image::open(&root, "decoded.png", &mut budget).unwrap();
    assert!(master.rgba == copy.rgba);
    assert!(Image::open(&root, "master.png", &mut 1024).is_err());
}

#[test]
fn downsampling_tints_only_the_marked_source_pixels() {
    let image = Image {
        w: 2,
        h: 1,
        rgba: vec![[255, 0, 0, 255], [0, 255, 0, 255]],
    };
    let mask = Image {
        w: 2,
        h: 1,
        rgba: vec![[255; 4], [255, 0, 0, 0]],
    };
    let resource: Resource =
        toml::from_str("id='tree'\nimage='a.png'\nsize=[2,1]\nanchor=[0,0]").unwrap();
    let strip = image
        .frames(&resource, Some(&mask), &mut { MAX_SPRITE_SAMPLES })
        .unwrap();
    let half = &strip.cells[0][1];
    assert_eq!(half.pixels, [0xff808000]); // Unowned.
    assert_eq!(half.tinted(0, 0x0000ff), 0xff007f80);
    assert_eq!(half.tinted(0, 0x00ff00), 0xff00ff00);
}

#[test]
fn raw_materials_are_independent_within_their_biome() {
    let dir = std::env::temp_dir().join(format!("coloniae-materials-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let mut def = String::from("schema=1\nid='cozy'\n");
    let load = |s: &str| {
        fs::write(dir.join("profile.toml"), s).unwrap();
        Visuals::load(VisualProfile::Cozy, &dir)
    };
    let ids = [
        ("meadow", 8),
        ("meadow2", 9),
        ("meadow3", 10),
        ("flower_meadow", 15),
        ("savannah", 0),
        ("steppe", 14),
        ("sand", 7),
        ("desert", 4),
    ];
    for (name, id) in ids {
        let path = dir.join(format!("{name}.png"));
        let mut png =
            png::Encoder::new(File::create_new(path).unwrap(), WIDTH as u32, HEIGHT as u32);
        png.set_color(png::ColorType::Rgb);
        png.write_header()
            .unwrap()
            .write_image_data(&[id, 100, 40].repeat(WIDTH * HEIGHT))
            .unwrap();
        def.push_str(&format!(
            "[[resource]]\nid='greenland.{name}'\nimage='{name}.png'\n"
        ));
        if id == 8 {
            for bad in [
                "span=0",
                "span=3",
                "span=4",
                "underlay='greenland.meadow1'",
                "underlay='greenland.meadow2'",
                "underlay='unknown'",
            ] {
                assert!(load(&format!("{def}{bad}")).is_err());
            }
            let single = load(&def).unwrap().for_set(0).unwrap();
            assert_eq!(single.ground(8).unwrap().origin, Origin::Unverified);
            assert!(load(&format!("{def}origin='gold'\n[[resource]]\nid='greenland.slate'\nimage='meadow.png'\norigin='independent'")).is_err());
            assert!(load(&format!("{def}origin='unknown'")).is_err());
            for other in [9, 10, 15] {
                assert!(single.ground(other).is_none());
            }
            assert!(load(&format!(
                "{def}[[resource]]\nid='greenland.meadow1'\nimage='meadow.png'"
            ))
            .is_err());
        }
    }
    let layered = |base: &str| {
        def.replace(
            "id='greenland.meadow2'",
            &format!("id='greenland.meadow2'\nunderlay='greenland.{base}'"),
        )
    };
    assert!(load(&layered("flower_meadow")).is_err());
    for (name, id) in [("meadow", 8), ("meadow1", 8), ("meadow3", 10)] {
        let p = load(&layered(name)).unwrap().for_set(0).unwrap();
        assert!(std::ptr::eq(p.base(9).unwrap(), p.ground(id).unwrap()));
        assert!(std::ptr::eq(p.detail(9).unwrap(), p.ground(9).unwrap()));
    }
    let visuals = load(&def).unwrap();
    assert!(visuals.for_set(0).unwrap().lava.is_none());
    let lava = "[lava]\norigin='independent'\nshadow=[0,0,0]\nbasalt=[40,20,20]\nrim=[120,90,90]\nember=[120,20,30]\nmolten=[210,50,10]\namber=[240,140,20]\ngold=[255,233,90]\n";
    assert!(load(&format!("{def}{lava}")).is_err());
    let hot = def.replace("greenland.meadow'", "greenland.lava'");
    let animated = load(&format!("{hot}{lava}")).unwrap();
    let pack = animated.for_set(0).unwrap();
    assert!(pack.coast.is_none() && pack.lava.is_some());
    for set in [1, 2] {
        assert!(animated.for_set(set).is_none());
    }
    assert!(load(&format!("{hot}{lava}speed=12")).is_err());
    assert!(load(&format!("{hot}{}", lava.replace("255", "256"))).is_err());
    fs::remove_dir_all(&dir).unwrap();
    for set in [1, 2] {
        assert!(visuals.for_set(set).is_none());
    }
    let pack = visuals.for_set(0).unwrap();
    for id in 0..64 {
        let expected = ids
            .iter()
            .find(|(_, raw)| *raw == id)
            .map(|_| u32::from_be_bytes([255, id, 100, 40]));
        assert_eq!(pack.ground(id).map(|t| t.levels[3].pixels[0]), expected);
    }
}

#[test]
fn vegetation_roles_roundtrip_and_reject_enlargement_over_budget() {
    let mut ids = BTreeSet::new();
    let mut words = BTreeSet::new();
    for role in vegetation::roles() {
        assert!(ids.insert(role.name.clone()));
        for (frame, word) in role.objects().enumerate() {
            assert!(words.insert(word));
            assert_eq!(vegetation::cell(word, 0, 0), Some((role.word, frame)));
            if !role.animated() {
                assert_eq!(
                    vegetation::cell(word, 7, u32::MAX),
                    Some((role.word, frame))
                );
            }
        }
    }
    assert_eq!((ids.len(), words.len()), (51, 160));
    let image = Image {
        w: 1,
        h: 1,
        rgba: vec![[255; 4]],
    };
    let r: Resource =
        toml::from_str("id='greenland.bush'\nimage='a.png'\nsize=[96,96]\nanchor=[48,72]").unwrap();
    let mut budget = 96 * 96;
    let err = image.frames(&r, Some(&image), &mut budget).err().unwrap();
    assert!(err.to_string().contains("compiled sprite budget"));
    assert!(budget < 96 * 96);
}

#[test]
#[ignore = "German Gold, editor and Cozy Greenland scenery"]
fn visual_scenery_matches_editor_slots_hotspots_and_independent_shadows() {
    use crate::{assets::Graphics, world::scenery::Group};
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let editor = fs::read(root.join("S2EDIT.EXE")).unwrap();
    // The tenth entry of each brush is outside the inclusive Chance(8).
    for (brush, group) in [
        (2, Group::Stones),
        (4, Group::Pebbles),
        (7, Group::Skeletons),
    ] {
        let start = 0xe36d0 + 10 * (brush - 1);
        let ids = editor[start..start + 9]
            .iter()
            .copied()
            .collect::<BTreeSet<_>>();
        let expected = scenery::DECOR
            .iter()
            .filter(|d| d.group == group && !matches!(d.word, 0xc80b | 0xc823 | 0xc824))
            .map(|d| d.word as u8)
            .collect();
        assert_eq!(ids, expected);
    }
    let gfx = Graphics::load(&root, 0).unwrap();
    let pack = Visuals::load(VisualProfile::Cozy, Path::new("visuals/cozy"))
        .unwrap()
        .for_set(0)
        .unwrap();
    let mut sprites = BTreeSet::new();
    let mut shadows = BTreeSet::new();
    for d in scenery::DECOR {
        let word = d.word;
        let slot = 500 + usize::from(word as u8) + if word >= 0xc823 { 16 } else { 0 };
        let gold = gfx.decoration(word).unwrap();
        assert_eq!(
            (gold.mission, gold.image, gold.shadow),
            (None, slot, slot + 100)
        );
        let (shadow, pic) = gfx.scenery(word, 0).unwrap();
        assert_eq!(shadow.is_some(), word != 0xc823);
        let pic = pic.unwrap();
        let left = pic.spans.iter().map(|s| s.x).min().unwrap();
        let strip = &pack.scenery[&word];
        let count = if d.group == Group::Stones { 1 } else { 2 };
        assert_eq!(
            (strip.frames, strip.variants, strip.origin),
            (1, count, Origin::Independent)
        );
        for (row, levels) in strip.cells.iter().enumerate() {
            let at = Node {
                x: 15 + row as i32,
                y: 16,
            };
            assert_eq!(levels[3].anchor, [2 - left, 2 + pic.hot_y], "{word:04x}");
            for (zoom, expected) in levels.iter().enumerate() {
                for phase in [0, 255] {
                    let (level, own) = pack.sprite(word, phase, at, zoom).unwrap();
                    assert!(own && std::ptr::eq(level, expected));
                    assert!(level.pixels.iter().any(|&p| p >> 24 != 0));
                }
            }
            // Probe between adjacent ribs, including the projected mask.
            // At 100% a narrow gap may share one pixel with the bone edge.
            let gaps = match (word, row) {
                (0xc807, 0) => Some([(32, 12), (36, 12), (40, 12), (44, 12)]),
                (0xc807, 1) => Some([(35, 12), (39, 12), (44, 12), (49, 12)]),
                (0xc808, 0) => Some([(14, 13), (16, 11), (19, 11), (20, 11)]),
                (0xc808, 1) => Some([(16, 13), (19, 13), (21, 13), (22, 13)]),
                _ => None,
            };
            for (x, y) in gaps.into_iter().flatten() {
                let one = &levels[3];
                let two = &levels[5];
                assert!(one.pixels[y * one.w + x] >> 24 < 60);
                assert!((0..2)
                    .any(|dy| (0..2).any(|dx| two.pixels[(2 * y + dy) * two.w + 2 * x + dx] == 0)));
            }
            let level = &levels[5];
            assert!(sprites.insert(&level.pixels));
            let mask = level
                .pixels
                .iter()
                .enumerate()
                .filter_map(|(i, &pixel)| {
                    let a = pixel >> 24;
                    ((1..=114).contains(&a) && pixel & 0xffffff == scale(0x37264e, a))
                        .then_some((i, a))
                })
                .collect::<Vec<_>>();
            assert!(
                !mask.is_empty() && shadows.insert(mask),
                "{word:04x} row {row}"
            );
        }
    }
    assert_eq!((sprites.len(), shadows.len()), (16, 16));
    let fixed = &pack.scenery[&SMALL_STONES].cells[0][3];
    for at in [
        Node::default(),
        Node { x: 89, y: 33 },
        Node { x: 19, y: 18 },
    ] {
        assert!(std::ptr::eq(
            pack.sprite(0xc803, 73, at, 3).unwrap().0,
            fixed
        ));
    }
}
