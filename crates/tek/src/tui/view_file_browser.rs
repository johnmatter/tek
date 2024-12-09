use crate::*;

impl Content<Tui> for FileBrowser {
    fn content (&self) -> impl Render<Tui> {
        Stack::down(|add|{
            let mut i = 0;
            for (_, name) in self.dirs.iter() {
                if i >= self.scroll {
                    add(&Tui::bold(i == self.index, name.as_str()))?;
                }
                i += 1;
            }
            for (_, name) in self.files.iter() {
                if i >= self.scroll {
                    add(&Tui::bold(i == self.index, name.as_str()))?;
                }
                i += 1;
            }
            add(&format!("{}/{i}", self.index))?;
            Ok(())
        })
    }
}
