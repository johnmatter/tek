use crate::*;

//#[derive(Debug)]
pub struct MidiPool {
    pub visible: bool,
    /// Collection of clips
    pub clips: Arc<RwLock<Vec<Arc<RwLock<MidiClip>>>>>,
    /// Selected clip
    pub clip: AtomicUsize,
    /// Mode switch
    pub mode: Option<PoolMode>,

    pub keys: InputMap<'static, Self, PoolCommand, TuiIn>,
    //pub keys:        SourceIter<'static>,
    //pub keys_rename: SourceIter<'static>,
    //pub keys_length: SourceIter<'static>,
    //pub keys_file:   SourceIter<'static>,
}

impl Default for MidiPool {
    fn default () -> Self {
        use PoolMode::*;
        Self {
            visible: true,
            clips: Arc::from(RwLock::from(vec![])),
            clip: 0.into(),
            mode: None,
            keys: InputMap::new()
                .layer(
                    SourceIter(include_str!("../../../../config/keys_edit.edn")))
                .layer_if(|pool: &Self|matches!(pool.mode, Some(Import(..))|Some(Export(..))),
                    SourceIter(include_str!("../../../../config/keys_pool_file.edn")))
                .layer_if(|pool: &Self|matches!(pool.mode, Some(Rename(..))),
                    SourceIter(include_str!("../../../../config/keys_clip_rename.edn")))
                .layer_if(|pool: &Self|matches!(pool.mode, Some(Length(..))),
                    SourceIter(include_str!("../../../../config/keys_clip_length.edn")))
        }
    }
}

has_clips!(|self: MidiPool|self.clips);

has_clip!(|self: MidiPool|self.clips().get(self.clip_index()).map(|c|c.clone()));

from!(|clip:&Arc<RwLock<MidiClip>>|MidiPool = {
    let model = Self::default();
    model.clips.write().unwrap().push(clip.clone());
    model.clip.store(1, Relaxed);
    model
});

impl MidiPool {
    pub fn clip_index (&self) -> usize {
        self.clip.load(Relaxed)
    }
    pub fn set_clip_index (&self, value: usize) {
        self.clip.store(value, Relaxed);
    }
    pub fn mode (&self) -> &Option<PoolMode> {
        &self.mode
    }
    pub fn mode_mut (&mut self) -> &mut Option<PoolMode> {
        &mut self.mode
    }
    pub fn begin_clip_length (&mut self) {
        let length = self.clips()[self.clip_index()].read().unwrap().length;
        *self.mode_mut() = Some(PoolMode::Length(
            self.clip_index(),
            length,
            ClipLengthFocus::Bar
        ));
    }
    pub fn begin_clip_rename (&mut self) {
        let name = self.clips()[self.clip_index()].read().unwrap().name.clone();
        *self.mode_mut() = Some(PoolMode::Rename(
            self.clip_index(),
            name
        ));
    }
    pub fn begin_import (&mut self) -> Usually<()> {
        *self.mode_mut() = Some(PoolMode::Import(
            self.clip_index(),
            FileBrowser::new(None)?
        ));
        Ok(())
    }
    pub fn begin_export (&mut self) -> Usually<()> {
        *self.mode_mut() = Some(PoolMode::Export(
            self.clip_index(),
            FileBrowser::new(None)?
        ));
        Ok(())
    }
    pub fn new_clip (&self) -> MidiClip {
        MidiClip::new("Clip", true, 4 * PPQ, None, Some(ItemTheme::random()))
    }
    pub fn cloned_clip (&self) -> MidiClip {
        let index    = self.clip_index();
        let mut clip = self.clips()[index].read().unwrap().duplicate();
        clip.color   = ItemTheme::random_near(clip.color, 0.25);
        clip
    }
    pub fn add_new_clip (&self) -> (usize, Arc<RwLock<MidiClip>>) {
        let clip = Arc::new(RwLock::new(self.new_clip()));
        let index = {
            let mut clips = self.clips.write().unwrap();
            clips.push(clip.clone());
            clips.len().saturating_sub(1)
        };
        self.clip.store(index, Relaxed);
        (index, clip)
    }
    pub fn delete_clip (&mut self, clip: &MidiClip) -> bool {
        let index = self.clips.read().unwrap().iter().position(|x|*x.read().unwrap()==*clip);
        if let Some(index) = index {
            self.clips.write().unwrap().remove(index);
            return true
        }
        false
    }
}
