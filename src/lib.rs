use anyhow::Result;

pub mod bsp {
    use std::fmt::{Debug, Formatter, Write};
    use std::rc::Rc;
    use anyhow::anyhow;
    use std::io; use std::fs::{File}; use std::os::unix::prelude::FileExt;

    #[derive(Copy, Clone)]
    pub enum LumpIndices{
        Entities = 0,
        Textures = 1,
        Planes = 2,
        Nodes = 3,
        Leafs = 4,
        Leaffaces = 5,
        Leafbrushes = 6,
        Models = 7,
        Brushes = 8,
        Brushsides = 9,
        Vertexes = 10,
        Meshverts = 11,
        Effects = 12,
        Faces = 13,
        Lightmaps = 14,
        Lightvols = 15,
        Visdata = 16
    }

    pub const LOOKUP_SIZES: [usize; 17] = [
        1, // Entities
        std::mem::size_of::<Texture>(),
        std::mem::size_of::<Plane>(),
        std::mem::size_of::<Node>(),
        std::mem::size_of::<Leaf>(),
        std::mem::size_of::<Leafface>(),
        std::mem::size_of::<Leafbrush>(),
        std::mem::size_of::<Model>(),
        std::mem::size_of::<Brush>(),
        std::mem::size_of::<Brushside>(),
        std::mem::size_of::<Vertex>(),
        std::mem::size_of::<Meshvert>(),
        std::mem::size_of::<Effect>(),
        std::mem::size_of::<Face>(),
        std::mem::size_of::<Lightmap>(),
        std::mem::size_of::<Lightvol>(),
        0, // Visdata ; dont use
    ];

    #[derive(Debug, Default, Clone)]
    pub struct Bsp<'a> {
        file_data_ptr: Option<&'a [u8]>,
        file_data: Option<Vec<u8>>,
        file_ptr: Option<Rc<std::fs::File>>,
        should_cache_all_data: bool,
        parse_all_on_build: bool,

        header: Header,
        dir_entries: [DirEntry; 17],
        entities: String,
        textures: Vec<Texture>,
        planes: Vec<Plane>,
        nodes: Vec<Node>,
        leafs: Vec<Leaf>,
        leaffaces: Vec<Leafface>,
        leafbrushes: Vec<Leafbrush>,
        models: Vec<Model>,
        brushes: Vec<Brush>,
        brushsides: Vec<Brushside>,
        vertexes: Vec<Vertex>,
        meshverts: Vec<Meshvert>,
        effects: Vec<Effect>,
        faces: Vec<Face>,
        lightmaps: Vec<Lightmap>,
        lightvols: Vec<Lightvol>,
        visdata: Visdata,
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
            let dat = self.read_data_source(0,
                std::mem::size_of::<Header>())?;

            let (magic_string, int_bytes) = dat.
                split_at(4);

            let binding = "IBSP".to_ascii_uppercase();
            let magic_str = binding.as_bytes();
            if std::ptr::eq(magic_string.as_ptr(),
                            magic_str.as_ptr()){
                return Err(anyhow!("ARgggg m8t-y, there's no IBSP magic string!"));
            }

            let version = i32::from_le_bytes(
                int_bytes.try_into()?);

            if self.should_cache_all_data{
                self.header.version = version;
                self.header.magic_string.clone_from_slice(
                    magic_str
                );
            }

            Ok(version)
        }

        pub fn get_dir_entry(&self, lump: LumpIndices) -> anyhow::Result<DirEntry> {
            let offset = std::mem::size_of::<Header>()
                + (lump as usize) * std::mem::size_of::<DirEntry>();

            let raw_bytes = self.read_data_source(offset,
                                                  std::mem::size_of::<DirEntry>())?;
            let (dir_offset, dir_len) = raw_bytes
                .split_at(4);

            let dir_offset = i32::from_le_bytes(
                dir_offset.try_into()?);

            let dir_len = i32::from_le_bytes(
                dir_len.try_into()?);

            Ok(DirEntry{
                offset: dir_offset,
                length: dir_len,
            })

        }

        fn get_num_entries(&self, lump: LumpIndices) -> anyhow::Result<usize> {
            let dir_entry = self.get_dir_entry(lump)?;
            Ok(dir_entry.length as usize / LOOKUP_SIZES[lump as usize])
        }

        fn get_data_offset(&self, lump: LumpIndices, index: usize) -> anyhow::Result<usize>{
            let dir_entry = self.get_dir_entry(lump)?;
            Ok(dir_entry.offset as usize + (index * LOOKUP_SIZES[lump as usize]))
        }

        fn get_int(dat: &[u8], offset: usize) -> anyhow::Result<i32> {
            let (_, dat_split) = dat.split_at(offset);
            let (int_bytes, _) = dat_split.split_at(4);
            Ok(i32::from_le_bytes(int_bytes.try_into()?))
        }

        fn get_float(dat: &[u8], offset: usize) -> anyhow::Result<f32> {
            let (_, dat_split) = dat.split_at(offset);
            let (int_bytes, _) = dat_split.split_at(4);
            Ok(f32::from_le_bytes(int_bytes.try_into()?))
        }

        fn get_ints(dat: &[u8], offset: usize, count: usize) -> anyhow::Result<Vec<i32>> {
            let (_, dat_split) = dat.split_at(offset);
            let (int_bytes, _) = dat_split.split_at(4*count);
            let mut out_vec = vec![0i32; count];
            for i in 0..count{
                out_vec[i] = i32::from_le_bytes(int_bytes[i*4..i*4+4].try_into()?);
            }
            Ok(out_vec)
        }

        fn get_floats(dat: &[u8], offset: usize, count: usize) -> anyhow::Result<Vec<f32>> {
            let (_, dat_split) = dat.split_at(offset);
            let (int_bytes, _) = dat_split.split_at(4*count);
            let mut out_vec = vec![0.0f32; count];
            for i in 0..count{
                out_vec[i] = f32::from_le_bytes(int_bytes[i*4..i*4+4].try_into()?);
            }
            Ok(out_vec)
        }

        pub fn get_raw_texture(&self, index: usize) -> anyhow::Result<Texture> {
            if index >= self.get_num_entries(LumpIndices::Textures)?{
                return Err(anyhow!("Index out of range"))
            }

            let data_offset = self.get_data_offset(LumpIndices::Textures, index)?;
            let data = self.read_data_source(data_offset,
            LOOKUP_SIZES[LumpIndices::Textures as usize])?;

            let (tex_name, ints) = data.split_at(64);
            let (flags, contents) = ints.split_at(4);


            let mut name: [u8; 64] = [0u8; 64];
            name.clone_from_slice(tex_name);
            Ok(Texture{
                name,
                flags: i32::from_le_bytes(flags.try_into()?),
                contents: i32::from_le_bytes(contents.try_into()?),
            })
        }

        pub fn get_raw_plane(&self, index: usize) -> anyhow::Result<Plane> {
            if index >= self.get_num_entries(LumpIndices::Planes)?{
                return Err(anyhow!("Index out of range"))
            }

            let data_offset = self.get_data_offset(LumpIndices::Planes, index)?;
            let data = self.read_data_source(data_offset,
                                             LOOKUP_SIZES[LumpIndices::Planes as usize])?;

            let float_list = Self::get_floats(data.as_slice(),
                                              0, 4)?;
            let mut normals: [f32; 3] = [0.0f32; 3];
            normals.copy_from_slice(float_list.get(0..3)
                .expect("Unable to index gotteded floats"));

            Ok(Plane{
                normal: normals,
                dist: float_list.get(3)
                    .expect("Unable to find last float!")
                    .clone()
            })
        }

        pub fn get_raw_node(&self, index: usize) -> anyhow::Result<Node> {
            if index >= self.get_num_entries(LumpIndices::Nodes)?{
                return Err(anyhow!("Index out of range"))
            }

            let data_offset = self.get_data_offset(LumpIndices::Nodes, index)?;
            let data = self.read_data_source(data_offset,
                                             LOOKUP_SIZES[LumpIndices::Nodes as usize])?;

            let int_list = Self::get_ints(data.as_slice(),
                                              0, 9)?;

            let mut children: [i32; 2] = [0i32; 2];
            children.copy_from_slice(int_list.get(1..3)
                .expect("Unable to index read integers"));

            let mut mins: [i32; 3] = [0i32; 3];
            mins.copy_from_slice(int_list.get(3..6)
                .expect("Unable to index read integers"));

            let mut maxs: [i32; 3] = [0i32; 3];
            maxs.copy_from_slice(int_list.get(6..9)
                .expect("Unable to index read integers"));


            Ok(Node{
                plane: int_list.get(0)
                    .expect("Unable to index integers").clone(),
                children,
                mins,
                maxs
            })
        }

        pub fn get_raw_leaf(&self, index: usize) -> anyhow::Result<Leaf> {
            if index >= self.get_num_entries(LumpIndices::Leafs)?{
                return Err(anyhow!("Index out of range"))
            }

            let data_offset = self.get_data_offset(LumpIndices::Leafs, index)?;
            let data = self.read_data_source(data_offset,
                                             LOOKUP_SIZES[LumpIndices::Leafs as usize])?;

            let int_list = Self::get_ints(data.as_slice(),
                                          0, 12)?;

            Ok(Leaf{
                cluster: int_list.get(0).unwrap().clone(),
                area: int_list.get(1).unwrap().clone(),
                mins: [int_list.get(2).unwrap().clone(),
                    int_list.get(3).unwrap().clone(),
                    int_list.get(4).unwrap().clone()],
                maxs: [int_list.get(5).unwrap().clone(),
                    int_list.get(6).unwrap().clone(),
                    int_list.get(7).unwrap().clone()],
                leafface: int_list.get(8).unwrap().clone(),
                n_leaffaces: int_list.get(9).unwrap().clone(),
                leafbrush: int_list.get(10).unwrap().clone(),
                n_leafbrushes: int_list.get(11).unwrap().clone()
            })
        }

        pub fn get_raw_leafface(&self, index: usize) -> anyhow::Result<Leafface> {
            if index >= self.get_num_entries(LumpIndices::Leaffaces)?{
                return Err(anyhow!("Index out of range"))
            }

            let data_offset = self.get_data_offset(LumpIndices::Leaffaces, index)?;
            let data = self.read_data_source(data_offset,
                                             LOOKUP_SIZES[LumpIndices::Leaffaces as usize])?;

            let int_list = Self::get_ints(data.as_slice(),
                                          0, 1)?;

            Ok(Leafface{
                face: int_list.get(0).unwrap().clone(),
            })
        }

        pub fn get_raw_leafbrush(&self, index: usize) -> anyhow::Result<Leafbrush> {
            if index >= self.get_num_entries(LumpIndices::Leafbrushes)?{
                return Err(anyhow!("Index out of range"))
            }

            let data_offset = self.get_data_offset(LumpIndices::Leafbrushes, index)?;
            let data = self.read_data_source(data_offset,
                                             LOOKUP_SIZES[LumpIndices::Leafbrushes as usize])?;

            let int_list = Self::get_ints(data.as_slice(),
                                          0, 1)?;

            Ok(Leafbrush{
                brush: int_list.get(0).unwrap().clone(),
            })
        }

        pub fn get_raw_model(&self, index: usize) -> anyhow::Result<Model> {
            if index >= self.get_num_entries(LumpIndices::Models)?{
                return Err(anyhow!("Index out of range"))
            }

            let data_offset = self.get_data_offset(LumpIndices::Models, index)?;
            let data = self.read_data_source(data_offset,
                                             LOOKUP_SIZES[LumpIndices::Models as usize])?;
            let float_list = Self::get_floats(data.as_slice(),
                                                0, 6)?;

            let int_list = Self::get_ints(data.as_slice(),
                                          24, 4)?;

            Ok(Model{
                mins: [float_list.get(0).unwrap().clone(),
                    float_list.get(1).unwrap().clone(),
                    float_list.get(2).unwrap().clone()],
                maxs: [float_list.get(3).unwrap().clone(),
                    float_list.get(4).unwrap().clone(),
                    float_list.get(5).unwrap().clone()],
                face: int_list.get(0).unwrap().clone(),
                n_faces: int_list.get(1).unwrap().clone(),
                brush: int_list.get(2).unwrap().clone(),
                n_brushes: int_list.get(3).unwrap().clone(),
            })

        }

        pub fn get_raw_brush(&self, index: usize) -> anyhow::Result<Brush> {
            if index >= self.get_num_entries(LumpIndices::Brushes)?{
                return Err(anyhow!("Index out of range"))
            }

            let data_offset = self.get_data_offset(LumpIndices::Brushes, index)?;
            let data = self.read_data_source(data_offset,
                                             LOOKUP_SIZES[LumpIndices::Brushes as usize])?;

            let int_list = Self::get_ints(data.as_slice(),
                                          0, 3)?;

            Ok(Brush{
                brushside: int_list.get(0).unwrap().clone(),
                n_brushsides: int_list.get(1).unwrap().clone(),
                texture: int_list.get(2).unwrap().clone(),
            })
        }

        pub fn get_raw_brushside(&self, index: usize) -> anyhow::Result<Brushside> {
            if index >= self.get_num_entries(LumpIndices::Brushsides)?{
                return Err(anyhow!("Index out of range"))
            }

            let data_offset = self.get_data_offset(LumpIndices::Brushsides, index)?;
            let data = self.read_data_source(data_offset,
                                             LOOKUP_SIZES[LumpIndices::Brushsides as usize])?;

            let int_list = Self::get_ints(data.as_slice(),
                                          0, 2)?;

            Ok(Brushside{
                plane: int_list.get(0).unwrap().clone(),
                texture: int_list.get(1).unwrap().clone(),
            })
        }

        pub fn get_raw_vertex(&self, index: usize) -> anyhow::Result<Vertex> {
            if index >= self.get_num_entries(LumpIndices::Vertexes)?{
                return Err(anyhow!("Index out of range"))
            }

            let data_offset = self.get_data_offset(LumpIndices::Vertexes, index)?;
            let data = self.read_data_source(data_offset,
                                             LOOKUP_SIZES[LumpIndices::Vertexes as usize])?;

            let float_list = Self::get_floats(data.as_slice(),
                                          0, 10)?;
            Ok(Vertex{
                position: [float_list.get(0).unwrap().clone(),
                    float_list.get(1).unwrap().clone(),
                    float_list.get(2).unwrap().clone()],
                texcoord: [[float_list.get(3).unwrap().clone(),
                    float_list.get(4).unwrap().clone()],
                    [float_list.get(5).unwrap().clone(),
                        float_list.get(6).unwrap().clone()]],
                normal: [float_list.get(7).unwrap().clone(),
                    float_list.get(8).unwrap().clone(),
                    float_list.get(9).unwrap().clone()],
                color: [data.get(40).unwrap().clone(),
                    data.get(41).unwrap().clone(),
                    data.get(42).unwrap().clone(),
                    data.get(43).unwrap().clone()]
            })
        }

        pub fn get_raw_meshvert(&self, index: usize) -> anyhow::Result<Meshvert> {
            if index >= self.get_num_entries(LumpIndices::Meshverts)?{
                return Err(anyhow!("Index out of range"))
            }

            let data_offset = self.get_data_offset(LumpIndices::Meshverts, index)?;
            let data = self.read_data_source(data_offset,
                                             LOOKUP_SIZES[LumpIndices::Meshverts as usize])?;

            let int_list = Self::get_ints(data.as_slice(),
                                          0, 1)?;

            Ok(Meshvert{
                offset: int_list.get(0).unwrap().clone(),
            })
        }

        pub fn get_raw_effect(&self, index: usize) -> anyhow::Result<Effect> {
            if index >= self.get_num_entries(LumpIndices::Effects)?{
                return Err(anyhow!("Index out of range"))
            }

            let data_offset = self.get_data_offset(LumpIndices::Effects, index)?;
            let data = self.read_data_source(data_offset,
                                             LOOKUP_SIZES[LumpIndices::Effects as usize])?;

            let (name, int_bytes) = data.split_at(64);
            let int_list = Self::get_ints(int_bytes,
                                          0, 2)?;

            let mut name_bytes: [u8;64] = [0u8; 64];
            name_bytes.copy_from_slice(name);

            Ok(Effect{
                name: name_bytes,
                brush: int_list.get(0).unwrap().clone(),
                unknown: int_list.get(1).unwrap().clone()
            })
        }

        pub fn get_raw_face(&self, index: usize) -> anyhow::Result<Face> {
            if index >= self.get_num_entries(LumpIndices::Faces)?{
                return Err(anyhow!("Index out of range"))
            }

            let data_offset = self.get_data_offset(LumpIndices::Faces, index)?;
            let data = self.read_data_source(data_offset,
                                             LOOKUP_SIZES[LumpIndices::Faces as usize])?;

            let int_list = Self::get_ints(data.as_slice(),
                                          0, 12)?;

            let float_list = Self::get_floats(data.as_slice(),
                                                48, 12)?;

            let int_list_two = Self::get_ints(data.as_slice(),
                                                    96, 2)?;

            Ok(Face{
                texture: int_list.get(0).unwrap().clone(),
                effect: int_list.get(1).unwrap().clone(),
                face_type: int_list.get(2).unwrap().clone(),
                vertex: int_list.get(3).unwrap().clone(),
                n_vertexes: int_list.get(4).unwrap().clone(),
                meshvert: int_list.get(5).unwrap().clone(),
                n_meshverts: int_list.get(6).unwrap().clone(),
                lm_index: int_list.get(7).unwrap().clone(),
                lm_start: [int_list.get(8).unwrap().clone(),
                    int_list.get(9).unwrap().clone()],
                lm_size: [int_list.get(10).unwrap().clone(),
                    int_list.get(11).unwrap().clone()],
                lm_origin: [float_list.get(0).unwrap().clone(),
                    float_list.get(1).unwrap().clone(),
                    float_list.get(2).unwrap().clone()],
                lm_vecs: [[float_list.get(3).unwrap().clone(),
                    float_list.get(4).unwrap().clone(),
                    float_list.get(5).unwrap().clone()],
                    [float_list.get(6).unwrap().clone(),
                        float_list.get(7).unwrap().clone(),
                        float_list.get(8).unwrap().clone()]],
                normal: [float_list.get(9).unwrap().clone(),
                    float_list.get(10).unwrap().clone(),
                    float_list.get(11).unwrap().clone()],
                size: [int_list_two.get(0).unwrap().clone(),
                    int_list_two.get(1).unwrap().clone()]
            })
        }

        pub fn get_raw_lightmap(&self, index: usize) -> anyhow::Result<Lightmap> {
            if index >= self.get_num_entries(LumpIndices::Lightmaps)?{
                return Err(anyhow!("Index out of range"))
            }

            let data_offset = self.get_data_offset(LumpIndices::Lightmaps, index)?;
            let data = self.read_data_source(data_offset,
                                             LOOKUP_SIZES[LumpIndices::Lightmaps as usize])?;

            let mut map: [[[u8; 3]; 128]; 128] = [[[0u8; 3]; 128]; 128];
            unsafe {
                std::ptr::copy(data.as_ptr(), map.as_ptr() as _, 128 * 128 * 3);
            }

            Ok(Lightmap{
                map
            })
        }

        pub fn get_raw_lightvol(&self, index: usize) -> anyhow::Result<Lightvol> {
            if index >= self.get_num_entries(LumpIndices::Lightvols)?{
                return Err(anyhow!("Index out of range"))
            }

            let data_offset = self.get_data_offset(LumpIndices::Lightvols, index)?;
            let data = self.read_data_source(data_offset,
                                             LOOKUP_SIZES[LumpIndices::Lightvols as usize])?;

            Ok(Lightvol{
                ambient: [data.get(0).unwrap().clone(),
                    data.get(1).unwrap().clone(),
                    data.get(2).unwrap().clone()],
                directional: [data.get(3).unwrap().clone(),
                    data.get(4).unwrap().clone(),
                    data.get(5).unwrap().clone()],
                dir: [data.get(6).unwrap().clone(),
                data.get(7).unwrap().clone()]
            })
        }

        pub fn get_raw_visdata(&self) -> anyhow::Result<Visdata> {
            let data_offset = self.get_data_offset(LumpIndices::Visdata, 0)?;
            let data = self.read_data_source(data_offset,
                                             LOOKUP_SIZES[LumpIndices::Visdata as usize])?;

            let int_list = Self::get_ints(data.as_slice(),
                                                0, 2)?;

            let byte_len: usize = (int_list.get(0).unwrap().clone()
                * int_list.get(1).unwrap().clone()) as usize;

            let mut vis_dat: Vec<u8> = Vec::new();
            vis_dat.copy_from_slice(data.get(8..(8+byte_len))
                .unwrap());

            Ok(Visdata{
                n_vecs: int_list.get(0).unwrap().clone(),
                sz_vecs: int_list.get(1).unwrap().clone(),
                vecs: vis_dat
            })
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

    #[derive(Default)]
    pub struct Visdata{
        n_vecs: i32,
        sz_vecs: i32,
        vecs: Vec<u8>,
    }
    impl Debug for Visdata{
        fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
            f.write_str("Visdata")?;
            std::fmt::Result::Ok(())
        }
    }
    impl Clone for Visdata{
        fn clone(&self) -> Self {
            Self{
                n_vecs: self.n_vecs,
                sz_vecs: self.sz_vecs,
                vecs: self.vecs.clone()
            }
        }
    }

}
