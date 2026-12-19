use anyhow::Result;

pub mod bsp {
    use std::rc::Rc;
    use anyhow::anyhow;
    use std::io; use std::fs::File; use std::os::unix::prelude::FileExt;

    #[derive(Debug, Default, Clone)]
    pub struct Bsp<'a> {
        file_data_ptr: Option<&'a [u8]>,
        file_data: Option<Vec<u8>>,
        file_ptr: Option<Rc<std::fs::File>>,
        should_cache_all_data: bool,
        parse_all_on_build: bool,

        header: Header,
        dir_entries: Vec<DirEntry>,

    }

    pub struct BspBuilder<'a>{
        bsp: Bsp<'a>,
    }

    impl<'a> BspBuilder<'a> {
        fn no_other_data_selected(&self) -> bool{
            self.bsp.file_data.is_none()
                && self.bsp.file_data_ptr.is_none()
                && self.bsp.file_ptr.is_none()
        }
        pub fn cache_data(mut self) -> Self {
            self.bsp.should_cache_all_data = true;
            self
        }
        pub fn parse_all_on_creation(mut self) -> Self {
            self.bsp.parse_all_on_build = true;
            self
        }
        pub fn read_file(mut self, file_name: &std::path::Path) -> anyhow::Result<Self> {
            if !self.no_other_data_selected(){
                return Err(anyhow!("Other data source configured for this BSP"));
            }

            self.bsp.file_ptr = Some(Rc::new(
                std::fs::File::open(file_name)?));

            Ok(self)
        }
        pub fn reference_data(mut self, data: &'a [u8]) -> anyhow::Result<Self> {
            if !self.no_other_data_selected(){
                return Err(anyhow!("Other data source configured for this BSP"));
            }

            self.bsp.file_data_ptr = Some(data);

            Ok(self)
        }
        pub fn copy_data(mut self, data: &[u8]) -> anyhow::Result<Self> {
            if !self.no_other_data_selected(){
                return Err(anyhow!("Other data source configured for this BSP"));
            }

            self.bsp.file_data = Some(
                Vec::from(data)
            );

            Ok(self)
        }
        pub fn build(self) -> Bsp<'a> {
            self.bsp
        }
    }
    impl<'a> Bsp<'a> {
        pub fn new() -> BspBuilder<'a> {
            BspBuilder{
                bsp: Bsp::default()
            }
        }

        fn read_data_source(&self, offset: usize, req_bytes: usize) -> anyhow::Result<Vec<u8>>{
            if let Some(fd) = &self.file_data{
                let res = fd.get(offset..offset + req_bytes);
                if let Some(d)= res{
                    Ok(d.to_vec())
                } else{
                    Err(anyhow!("File data out of range"))
                }
            } else if let Some(dp) = self.file_data_ptr{
                let res = dp.get(offset..offset + req_bytes);
                if let Some(d) = res{
                    Ok(d.to_vec())
                } else{
                    Err(anyhow!("File data out of range"))
                }
            } else if let Some(fp) = &self.file_ptr{
                let mut out_items = vec![0u8; req_bytes];
                let res = fp.read_exact_at(out_items.as_mut_slice(), offset as u64);
                if res.is_ok(){
                    Ok(out_items)
                } else{
                    Err(anyhow!("Failed to read file"))
                }

            } else{
                Err(anyhow!("No data source configured!"))
            }
        }

        pub fn load_header(&mut self) -> anyhow::Result<i32> {
            let dat = self.read_data_source(0, 8)?;

            let (magic_string, int_bytes) = dat.
                split_at(4);

            let binding = "IBSP".to_ascii_uppercase();
            let magic_str = binding.as_bytes();
            if std::ptr::eq(magic_string.as_ptr(),
                            magic_str.as_ptr()){
                return Err(anyhow!("ARgggg m8t-y, there's no IBSP magic string!"));
            }

            let version = i32::from_le_bytes(
                int_bytes.try_into().expect("Unable to get bytes"));

            if self.should_cache_all_data{
                self.header.version = version;
                self.header.magic_string.clone_from_slice(
                    magic_str
                );
            }

            Ok(version)
        }

        pub fn get_dir_entry(&self, index: i32) -> anyhow::Result<DirEntry> {
            todo!()
        }

        pub fn get_raw_texture(&self, index: i32) -> anyhow::Result<Texture> {
            todo!()
        }

        pub fn get_raw_plane(&self, index: i32) -> anyhow::Result<Plane> {
            todo!()
        }

        pub fn get_raw_node(&self, index: i32) -> anyhow::Result<Node> {
            todo!()
        }

        pub fn get_raw_leaf(&self, index: i32) -> anyhow::Result<Leaf> {
            todo!()
        }

        pub fn get_raw_leafface(&self, index: i32) -> anyhow::Result<Leafface> {
            todo!()
        }

        pub fn get_raw_leafbrush(&self, index: i32) -> anyhow::Result<Leafbrush> {
            todo!()
        }

        pub fn get_raw_model(&self, index: i32) -> anyhow::Result<Model> {
            todo!()
        }

        pub fn get_raw_brush(&self, index: i32) -> anyhow::Result<Brush> {
            todo!()
        }

        pub fn get_raw_brushside(&self, index: i32) -> anyhow::Result<Brushside> {
            todo!()
        }

        pub fn get_raw_vertex(&self, index: i32) -> anyhow::Result<Vertex> {
            todo!()
        }

        pub fn get_raw_meshvert(&self, index: i32) -> anyhow::Result<Meshvert> {
            todo!()
        }

        pub fn get_raw_effect(&self, index: i32) -> anyhow::Result<Effect> {
            todo!()
        }

        pub fn get_raw_face(&self, index: i32) -> anyhow::Result<Face> {
            todo!()
        }

        pub fn get_raw_lightmap(&self, index: i32) -> anyhow::Result<Lightmap> {
            todo!()
        }

        pub fn get_raw_lightvol(&self, index: i32) -> anyhow::Result<Lightvol> {
            todo!()
        }

        pub fn get_raw_visdata(&self) -> anyhow::Result<Visdata> {
            todo!()
        }
    }

    #[derive(Debug, Default, Clone)]
    #[repr(C, packed(1))]
    pub struct Header {
        magic_string: [u8; 4],
        version: i32,
    }

    #[derive(Default, Debug, Copy, Clone)]
    #[repr(C, packed(1))]
    pub struct DirEntry {
        offset: i32,
        length: i32
    }

    #[derive(Debug, Clone)]
    #[repr(C, packed(1))]
    pub struct Texture{
        name: [u8; 64],
        flags: i32,
        contents: i32,
    }

    #[derive(Debug, Clone)]
    #[repr(C, packed(1))]
    pub struct Plane{
        normal: [f32; 3],
        dist: f32,
    }

    #[derive(Debug, Clone)]
    #[repr(C, packed(1))]
    pub struct Node{
        plane: i32,
        children: [i32; 2],
        mins: [i32; 3],
        maxs: [i32; 3],
    }

    #[derive(Debug, Clone)]
    #[repr(C, packed(1))]
    pub struct Leaf{
        cluster: i32,
        area: i32,
        mins: [i32; 3],
        maxs: [i32; 3],
        leafface: i32,
        n_leaffaces: i32,
        leafbrush: i32,
        n_leafbrushes: i32,
    }

    #[derive(Debug, Clone)]
    #[repr(C, packed(1))]
    pub struct Leafface{
        face: i32,
    }

    #[derive(Debug, Clone)]
    #[repr(C, packed(1))]
    pub struct Leafbrush{
        brush: i32,
    }

    #[derive(Debug, Clone)]
    #[repr(C, packed(1))]
    pub struct Model{
        mins: [f32; 3],
        maxs: [f32; 3],
        face: i32,
        n_faces: i32,
        brush: i32,
        n_brushes: i32,
    }

    #[derive(Debug, Clone)]
    #[repr(C, packed(1))]
    pub struct Brush{
        brushside: i32,
        n_brushsides: i32,
        texture: i32,
    }

    #[derive(Debug, Clone)]
    #[repr(C, packed(1))]
    pub struct Brushside{
        plane: i32,
        texture: i32,
    }

    #[derive(Debug, Clone)]
    #[repr(C, packed(1))]
    pub struct Vertex{
        position: [f32; 3],
        texcoord: [[f32; 2]; 2],
        normal: [f32; 3],
        color: [u8; 4],
    }

    #[derive(Debug, Clone)]
    #[repr(C, packed(1))]
    pub struct Meshvert{
        offset: i32,
    }

    #[derive(Debug, Clone)]
    #[repr(C, packed(1))]
    pub struct Effect{
        name: [u8; 64],
        brush: i32,
        unknown: i32,
    }

    #[derive(Debug, Clone)]
    #[repr(C, packed(1))]
    pub struct Face{
        texture: i32,
        effect: i32,
        face_type: i32,
        vertex: i32,
        n_vertexes: i32,
        meshvert: i32,
        n_meshverts: i32,
        lm_index: i32,
        lm_start: [i32; 2],
        lm_size: [i32; 2],
        lm_origin: [f32; 3],
        lm_vecs: [[f32; 3]; 2],
        normal: [f32; 3],
        size: [i32; 2],
    }

    #[derive(Debug, Clone)]
    #[repr(C, packed(1))]
    pub struct Lightmap{
        map: [[[u8; 3]; 128]; 128],
    }

    #[derive(Debug, Clone)]
    #[repr(C, packed(1))]
    pub struct Lightvol{
        ambient: [u8; 3],
        directional: [u8; 3],
        dir: [u8; 2],
    }

    #[repr(C, packed(1))]
    pub struct Visdata{
        n_vecs: i32,
        sz_vecs: i32,
        vecs: Vec<u8>,
    }

}
