use crate::*;
use jack::contrib::*;

pub trait SyncToTransport {
    fn client (&self) -> Client;
    fn sync_lead (&self, enable: bool, cb: impl Fn(TimebaseInfo)->Position) -> Usually<()> {
        if enable {
            self.client().register_timebase_callback(false, cb)?;
        }
        Ok(())
    }
    fn sync_follow (&self, enable: bool) -> Usually<()> {
        // TODO: sync follow
        Ok(())
    }
}

impl SyncToTransport for JackClient {
    fn client (&self) -> Client { self.inner() }
}
