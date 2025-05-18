use crate::*;

#[tengri_proc::command(Option<Dialog>)]
impl DialogCommand {
    fn dismiss (dialog: &mut Option<Dialog>) -> Perhaps<Self> {
        *dialog = None;
        Ok(None)
    }
}
