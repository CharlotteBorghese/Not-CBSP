use Not_CBSP::bsp::*;

#[test]
fn test_bsp_load_header() {
    let file_path = std::path::Path::new("test.bsp");
    let mut base_bsp = Bsp::new()
        .read_file(file_path).expect("Cannot load bsp")
        .cache_data()
        .build();

    let header = base_bsp.load_header()
        .expect("Cannot load bsp header");

    println!("{:#?}", header);
}