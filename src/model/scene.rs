/// A collection of phrases to play on each track.
pub struct Scene {
    pub name:  String,
    pub clips: Vec<Option<usize>>,
}

impl Scene {
    pub fn new (name: impl AsRef<str>, clips: impl AsRef<[Option<usize>]>) -> Self {
        Self {
            name: name.as_ref().into(),
            clips: clips.as_ref().iter().map(|x|x.clone()).collect()
        }
    }
}
