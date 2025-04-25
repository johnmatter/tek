use crate::*;

atom_command!(FileBrowserCommand: |state: MidiPool| {
    ("begin"   [] Some(Self::Begin))
    ("cancel"  [] Some(Self::Cancel))
    ("confirm" [] Some(Self::Confirm))
    ("select"  [i: usize] Some(Self::Select(i.expect("no index"))))
    ("chdir"   [p: PathBuf] Some(Self::Chdir(p.expect("no path"))))
    ("filter"  [f: Arc<str>] Some(Self::Filter(f.expect("no filter"))))
});

command!(|self: FileBrowserCommand, state: MidiPool|{
    use PoolMode::*;
    use FileBrowserCommand::*;
    let mode = &mut state.mode;
    match mode {
        Some(Import(index, ref mut browser)) => match self {
            Cancel => { *mode = None; },
            Chdir(cwd) => { *mode = Some(Import(*index, FileBrowser::new(Some(cwd))?)); },
            Select(index) => { browser.index = index; },
            Confirm => if browser.is_file() {
                let index = *index;
                let path  = browser.path();
                *mode = None;
                PoolClipCommand::Import(index, path).execute(state)?;
            } else if browser.is_dir() {
                *mode = Some(Import(*index, browser.chdir()?));
            },
            _ => todo!(),
        },
        Some(Export(index, ref mut browser)) => match self {
            Cancel => { *mode = None; },
            Chdir(cwd) => { *mode = Some(Export(*index, FileBrowser::new(Some(cwd))?)); },
            Select(index) => { browser.index = index; },
            _ => unreachable!()
        },
        _ => unreachable!(),
    };
    None
});
