use not_cbsp::bsp::*;

fn open_test_bsp() -> Bsp<'static> {
    let file_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("test.bsp");
    Bsp::new()
        .read_file(&file_path)
        .expect("Cannot load bsp")
        .build()
}

#[test]
fn test_bsp_load_header() {
    let mut base_bsp = open_test_bsp();

    let header = base_bsp.load_header()
        .expect("Cannot load bsp header");

    println!("{:#?}", header);
}

#[test]
fn test_bsp_dump_everything() {
    let mut bsp = open_test_bsp();

    bsp.load_header().expect("Cannot load bsp header");

    // Helper macro: call get_raw_* until it errors with "Index out of range"
    macro_rules! dump_lump {
        ($getter:ident, $label:literal) => {{
            let mut i = 0;
            while let Ok(item) = bsp.$getter(i) {
                println!("{}[{}]: {:#?}", $label, i, item);
                i += 1;
            }
            println!("--- {} lump: {} entries ---\n", $label, i);
        }};
    }

    // NOTE: the Entities lump (0) is a null-terminated string blob,
    // and there's no raw-accessor for it, so it's skipped here.

    dump_lump!(get_raw_texture,    "Texture");
    dump_lump!(get_raw_plane,      "Plane");
    dump_lump!(get_raw_node,       "Node");
    dump_lump!(get_raw_leaf,       "Leaf");
    dump_lump!(get_raw_leafface,   "Leafface");
    dump_lump!(get_raw_leafbrush,  "Leafbrush");
    dump_lump!(get_raw_model,      "Model");
    dump_lump!(get_raw_brush,      "Brush");
    dump_lump!(get_raw_brushside,  "Brushside");
    dump_lump!(get_raw_vertex,     "Vertex");
    dump_lump!(get_raw_meshvert,   "Meshvert");
    dump_lump!(get_raw_effect,     "Effect");
    dump_lump!(get_raw_face,       "Face");

    // Visdata is a single lump, not indexed
    match bsp.get_raw_visdata() {
        Ok(visdata) => println!("Visdata: {:#?}", visdata),
        Err(e) => println!("Visdata lump missing or unreadable: {}", e),
    }
}