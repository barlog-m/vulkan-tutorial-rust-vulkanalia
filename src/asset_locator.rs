use std::fs;
use std::path::PathBuf;

pub struct AssetLocator {
    root: PathBuf,
}

impl AssetLocator {
    pub fn new() -> Self {
        /*
        let root = std::env::current_exe()?
            .parent()
            .unwrap()
            .to_path_buf();
         */
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        Self { root }
    }

    pub fn get_texture_path(&self, id: &str) -> PathBuf {
        self.root
            .join("assets")
            .join("textures")
            .join(id)
            .with_extension("ktx2")
    }

    pub fn get_model_path(&self, id: &str) -> PathBuf {
        self.root
            .join("assets")
            .join("models")
            .join(id)
            .join(id)
            .with_extension("gltf")
    }

    pub fn get_model_texture_albedo_path(&self, id: &str) -> PathBuf {
        self.root
            .join("assets")
            .join("models")
            .join(id)
            .join(format!("{}_albedo", id))
            .with_extension("ktx2")
    }

    pub fn load_texture(&self, name: &str) -> Vec<u8> {
        match fs::read(self.get_texture_path(name)) {
            Ok(bytes) => bytes,
            Err(e) => panic!("error load texture {}: {:?}", name, e),
        }
    }
}

