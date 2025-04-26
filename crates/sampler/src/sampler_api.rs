use crate::*;

expose!([self: Sampler]
    ([Arc<str>])
    ([Option<Arc<RwLock<Sample>>>])
    ([PathBuf])
    ([f32])
    ([u7] (":pitch"  (self.note_pos() as u8).into()) // TODO
          (":sample" (self.note_pos() as u8).into()))
    ([usize] (":sample-up"    self.note_pos().min(119) + 8)
             (":sample-down"  self.note_pos().max(8)   - 8)
             (":sample-left"  self.note_pos().min(126) + 1)
             (":sample-right" self.note_pos().max(1)   - 1)));

impose!([state: Sampler]
    (FileBrowserCommand:
        ("begin"   [] Some(Self::Begin))
        ("cancel"  [] Some(Self::Cancel))
        ("confirm" [] Some(Self::Confirm))
        ("select"  [i: usize] Some(Self::Select(i.expect("no index"))))
        ("chdir"   [p: PathBuf] Some(Self::Chdir(p.expect("no path"))))
        ("filter"  [f: Arc<str>] Some(Self::Filter(f.expect("no filter")))))
    (SamplerCommand:
        ("import" [,..a]
            FileBrowserCommand::try_from_expr(state, a).map(Self::Import))
        ("select" [i: usize]
            Some(Self::Select(i.expect("no index"))))
        ("record/begin" [i: u7]
            Some(Self::RecordBegin(i.expect("no index"))))
        ("record/cancel" []
            Some(Self::RecordCancel))
        ("record/finish" []
            Some(Self::RecordFinish))
        ("set/sample" [i: u7, s: Option<Arc<RwLock<Sample>>>]
            Some(Self::SetSample(i.expect("no index"), s.expect("no sampler"))))
        ("set/start" [i: u7, s: usize]
            Some(Self::SetStart(i.expect("no index"), s.expect("no start"))))
        ("set/gain" [i: u7, g: f32]
            Some(Self::SetGain(i.expect("no index"), g.expect("no gain"))))
        ("note/on" [p: u7, v: u7]
            Some(Self::NoteOn(p.expect("no pitch"), v.expect("no velocity"))))
        ("note/off" [p: u7]
            Some(Self::NoteOff(p.expect("no pitch"))))));

defcom! { |self, state: Sampler|
    SamplerCommand {

        Import(cmd: FileBrowserCommand) => match cmd {
            FileBrowserCommand::Begin => {
                //let voices = &state.state.voices;
                //let sample = Arc::new(RwLock::new(Sample::new("", 0, 0, vec![])));
                state.mode = Some(SamplerMode::Import(0, FileBrowser::new(None)?));
                None
            },
            _ => {
                println!("\n\rtodo: import: filebrowser: {cmd:?}");
                None
            }
        }

        Select(index: usize) => {
            let old = state.note_pos();
            state.set_note_pos(index);
            Some(Self::Select(old))
        }

        RecordBegin(pitch: u7) => {
            state.begin_recording(pitch.as_int() as usize);
            None
        }

        RecordCancel => {
            state.cancel_recording();
            None
        }

        RecordFinish => {
            state.finish_recording();
            None
        }

        SetSample(pitch: u7, sample: Option<Arc<RwLock<Sample>>>) => {
            let i = pitch.as_int() as usize;
            let old = state.mapped[i].clone();
            state.mapped[i] = sample;
            Some(Self::SetSample(pitch, old))
        }

        SetStart(pitch: u7, frame: usize) => {
            println!("\n\rtodo: {self:?}");
            None
        }

        SetGain(pitch: u7, gain: f32) => {
            println!("\n\rtodo: {self:?}");
            None
        }

        NoteOn(pitch: u7, velocity: u7) => {
            println!("\n\rtodo: {self:?}");
            None
        }

        NoteOff(pitch: u7) => {
            println!("\n\rtodo: {self:?}");
            None
        }

    }

}
