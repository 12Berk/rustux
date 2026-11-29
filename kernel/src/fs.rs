use alloc::{
    collections::{btree_map::Iter, BTreeMap},
    string::String,
};

/// RAM uzerinde calisan basit duz dosya sistemi (reboot'ta silinir).
pub struct Fs {
    files: BTreeMap<String, String>,
}

impl Fs {
    pub fn new() -> Self {
        Self { files: BTreeMap::new() }
    }

    pub fn exists(&self, n: &str) -> bool {
        self.files.contains_key(n)
    }

    pub fn create(&mut self, n: &str) -> Result<(), &'static str> {
        if self.exists(n) {
            return Err("dosya zaten var");
        }
        self.files.insert(String::from(n), String::new());
        Ok(())
    }

    pub fn read(&self, n: &str) -> Option<&str> {
        self.files.get(n).map(|s| s.as_str())
    }

    pub fn write(&mut self, n: &str, content: String) {
        self.files.insert(String::from(n), content);
    }

    pub fn append(&mut self, n: &str, content: &str) -> Result<(), &'static str> {
        match self.files.get_mut(n) {
            Some(f) => {
                f.push_str(content);
                Ok(())
            }
            None => Err("dosya bulunamadi"),
        }
    }

    pub fn remove(&mut self, n: &str) -> Result<(), &'static str> {
        self.files.remove(n).map(|_| ()).ok_or("dosya bulunamadi")
    }

    pub fn rename(&mut self, a: &str, b: &str) -> Result<(), &'static str> {
        if !self.exists(a) {
            return Err("kaynak dosya bulunamadi");
        }
        if self.exists(b) {
            return Err("hedef dosya zaten var");
        }
        let c = self.files.remove(a).unwrap();
        self.files.insert(String::from(b), c);
        Ok(())
    }

    pub fn copy(&mut self, a: &str, b: &str) -> Result<(), &'static str> {
        let c = self.files.get(a).cloned().ok_or("kaynak dosya bulunamadi")?;
        if self.exists(b) {
            return Err("hedef dosya zaten var");
        }
        self.files.insert(String::from(b), c);
        Ok(())
    }

    pub fn iter(&self) -> Iter<'_, String, String> {
        self.files.iter()
    }
}
