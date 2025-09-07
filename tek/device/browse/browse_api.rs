use crate::*;

#[tengri_proc::expose]
impl Browse {
    fn _todo_stub_path_buf (&self) -> PathBuf {
        todo!()
    }
    fn _todo_stub_usize (&self) -> usize {
        todo!()
    }
    fn _todo_stub_arc_str (&self) -> Arc<str> {
        todo!()
    }
}

def_command!(BrowseCommand: |browse: Browse| {
    SetVisible => Ok(None),
    SetPath { address: PathBuf } => Ok(None),
    SetSearch { filter: Arc<str> } => Ok(None),
    SetCursor { cursor: usize } => Ok(None),
});

// Commands supported by [Browse]
//#[derive(Debug, Clone, PartialEq)]
//pub enum BrowseCommand {
    //Begin,
    //Cancel,
    //Confirm,
    //Select(usize),
    //Chdir(PathBuf),
    //Filter(Arc<str>),
//}
    //fn begin (browse: &mut Browse) => {
        //unreachable!();
    //}
    //fn cancel (browse: &mut Browse) => {
        //todo!()
        ////browse.mode = None;
        ////Ok(None)
    //}
    //fn confirm (browse: &mut Browse) => {
        //todo!()
        ////Ok(match browse.mode {
            ////Some(PoolMode::Import(index, ref mut browse)) => {
                ////if browse.is_file() {
                    ////let path = browse.path();
                    ////browse.mode = None;
                    ////let _undo = PoolClipCommand::import(browse, index, path)?;
                    ////None
                ////} else if browse.is_dir() {
                    ////browse.mode = Some(PoolMode::Import(index, browse.chdir()?));
                    ////None
                ////} else {
                    ////None
                ////}
            ////},
            ////Some(PoolMode::Export(index, ref mut browse)) => {
                ////todo!()
            ////},
            ////_ => unreachable!(),
        ////})
    //}
    //fn select (browse: &mut Browse, index: usize) => {
        //todo!()
        ////Ok(match browse.mode {
            ////Some(PoolMode::Import(index, ref mut browse)) => {
                ////browse.index = index;
                ////None
            ////},
            ////Some(PoolMode::Export(index, ref mut browse)) => {
                ////browse.index = index;
                ////None
            ////},
            ////_ => unreachable!(),
        ////})
    //}
    //fn chdir (browse: &mut Browse, dir: PathBuf) => {
        //todo!()
        ////Ok(match browse.mode {
            ////Some(PoolMode::Import(index, ref mut browse)) => {
                ////browse.mode = Some(PoolMode::Import(index, Browse::new(Some(dir))?));
                ////None
            ////},
            ////Some(PoolMode::Export(index, ref mut browse)) => {
                ////browse.mode = Some(PoolMode::Export(index, Browse::new(Some(dir))?));
                ////None
            ////},
            ////_ => unreachable!(),
        ////})
    //}
    //fn filter (browse: &mut Browse, filter: Arc<str>) => {
        //todo!()
    //}
