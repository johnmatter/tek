use crate::*;

def_command!(ArrangementCommand: |arranger: Arrangement| {

    Home => { arranger.editor = None; Ok(None) },

    Edit => {
        let selection = arranger.selection().clone();
        arranger.editor = if arranger.editor.is_some() {
            None
        } else {
            match selection {
                Selection::TrackClip { track, scene } => {
                    let clip = &mut arranger.scenes_mut()[scene].clips[track];
                    if clip.is_none() {
                        //app.clip_auto_create();
                        *clip = Some(Arc::new(RwLock::new(MidiClip::new(
                            &format!("t{track:02}s{scene:02}"),
                            false, 384, None, Some(ItemTheme::random())
                        ))));
                    }
                    clip.as_ref().map(|c|c.into())
                }
                _ => {
                    None
                }
            }
        };
        if let Some(editor) = arranger.editor.as_mut() {
            if let Some(clip) = editor.clip() {
                let length = clip.read().unwrap().length.max(1);
                let width  = arranger.inner_size.w().saturating_sub(20).max(1);
                editor.set_time_zoom(length / width);
                editor.redraw();
            }
        }
        Ok(None)
    },

    //// Set the selection
    Select { selection: Selection } => { *arranger.selection_mut() = *selection; Ok(None) },

    //// Launch the selected clip or scene
    Launch => {
        match *arranger.selection() {
            Selection::Track(t) => {
                arranger.tracks[t].sequencer.enqueue_next(None)
            },
            Selection::TrackClip { track, scene } => {
                arranger.tracks[track].sequencer.enqueue_next(arranger.scenes[scene].clips[track].as_ref())
            },
            Selection::Scene(s) => {
                for t in 0..arranger.tracks.len() {
                    arranger.tracks[t].sequencer.enqueue_next(arranger.scenes[s].clips[t].as_ref())
                }
            },
            _ => {}
        };
        Ok(None)
    },

    //// Set the color of the selected entity
    SetColor { palette: Option<ItemTheme> } => {
        let mut palette = palette.unwrap_or_else(||ItemTheme::random());
        let selection   = *arranger.selection();
        Ok(Some(Self::SetColor { palette: Some(match selection {
            Selection::Mix => {
                std::mem::swap(&mut palette, &mut arranger.color);
                palette
            },
            Selection::Scene(s) => {
                std::mem::swap(&mut palette, &mut arranger.scenes[s].color);
                palette
            }
            Selection::Track(t) => {
                std::mem::swap(&mut palette, &mut arranger.tracks[t].color);
                palette
            }
            Selection::TrackClip { track, scene } => {
                if let Some(ref clip) = arranger.scenes[scene].clips[track] {
                    let mut clip = clip.write().unwrap();
                    std::mem::swap(&mut palette, &mut clip.color);
                    palette
                } else {
                    return Ok(None)
                }
            },
            _ => todo!()
        }) }))
    },

    Track { track: TrackCommand } => { todo!("delegate") },

    TrackAdd => {
        let index = arranger.track_add(None, None, &[], &[])?.0;
        *arranger.selection_mut() = match arranger.selection() {
            Selection::Track(_) => Selection::Track(index),
            Selection::TrackClip { track: _, scene } => Selection::TrackClip {
                track: index, scene: *scene
            },
            _ => *arranger.selection()
        };
        Ok(Some(Self::TrackDelete { index }))
    },

    TrackSwap { index: usize, other: usize } => {
        let index = *index;
        let other = *other;
        Ok(Some(Self::TrackSwap { index, other }))
    },

    TrackDelete { index: usize } => {
        let index = *index;
        let exists = arranger.tracks().get(index).is_some();
        if exists {
            let track = arranger.tracks_mut().remove(index);
            let Track { sequencer: Sequencer { midi_ins, midi_outs, .. }, .. } = track;
            for port in midi_ins.into_iter() {
                port.close()?;
            }
            for port in midi_outs.into_iter() {
                port.close()?;
            }
            for scene in arranger.scenes_mut().iter_mut() {
                scene.clips.remove(index);
            }
        }
        Ok(None)
        //TODO:Ok(Some(Self::TrackAdd ( index, track: Some(deleted_track) })
    },

    MidiIn { input: MidiInputCommand } => {
        todo!("delegate"); Ok(None)
    },

    MidiInAdd => {
        arranger.midi_in_add()?;
        Ok(None)
    },

    MidiOut { output: MidiOutputCommand } => {
        todo!("delegate");
        Ok(None)
    },

    MidiOutAdd => {
        arranger.midi_out_add()?;
        Ok(None)
    },

    Device { command: DeviceCommand } => {
        todo!("delegate");
        Ok(None)
    },

    DeviceAdd { index: usize } => {
        todo!("delegate");
        Ok(None)
    },

    Scene { scene: SceneCommand } => {
        todo!("delegate");
        Ok(None)
    },

    OutputAdd => {
        arranger.midi_outs.push(MidiOutput::new(
            arranger.jack(),
            &format!("/M{}", arranger.midi_outs.len() + 1),
            &[]
        )?);
        Ok(None)
    },

    InputAdd => {
        arranger.midi_ins.push(MidiInput::new(
            arranger.jack(),
            &format!("M{}/", arranger.midi_ins.len() + 1),
            &[]
        )?);
        Ok(None)
    },

    SceneAdd => {
        let index = arranger.scene_add(None, None)?.0;
        *arranger.selection_mut() = match arranger.selection() {
            Selection::Scene(_) => Selection::Scene(index),
            Selection::TrackClip { track, scene } => Selection::TrackClip {
                track: *track,
                scene: index
            },
            _ => *arranger.selection()
        };
        Ok(None) // TODO
    },

    SceneSwap { index: usize, other: usize } => {
        let index = *index;
        let other = *other;
        Ok(Some(Self::SceneSwap { index, other }))
    },

    SceneDelete { index: usize } => {
        let index = *index;
        let scenes = arranger.scenes_mut();
        Ok(if scenes.get(index).is_some() {
            let _scene = scenes.remove(index);
            None
        } else {
            None
        })
    },

    SceneLaunch { index: usize } => {
        let index = *index;
        for track in 0..arranger.tracks.len() {
            let clip = arranger.scenes[index].clips[track].as_ref();
            arranger.tracks[track].sequencer.enqueue_next(clip);
        }
        Ok(None)
    },

    Clip { scene: ClipCommand } => {
        todo!("delegate")
    },

    ClipGet { a: usize, b: usize } => {
        //(Get      [a: usize, b: usize]          cmd_todo!("\n\rtodo: clip: get: {a} {b}"))
            //("get"     [a: usize, b: usize] Some(Self::Get(a.unwrap(), b.unwrap())))
        todo!()
    },

    ClipPut { a: usize, b: usize } => {
        //(Put      [t: usize, s: usize, c: MaybeClip]
            //Some(Self::Put(t, s, arranger.clip_put(t, s, c))))
            //("put"     [a: usize, b: usize, c: MaybeClip] Some(Self::Put(a.unwrap(), b.unwrap(), c.unwrap())))
        todo!()
    },

    ClipDel { a: usize, b: usize } => {
        //("delete"  [a: usize, b: usize] Some(Self::Put(a.unwrap(), b.unwrap(), None))))
        todo!()
    },

    ClipEnqueue { a: usize, b: usize } => {
        //(Enqueue  [t: usize, s: usize]
            //cmd!(arranger.tracks[t].sequencer.enqueue_next(arranger.scenes[s].clips[t].as_ref())))
            //("enqueue" [a: usize, b: usize] Some(Self::Enqueue(a.unwrap(), b.unwrap())))
        todo!()
    },

    ClipSwap { a: usize, b: usize }=> {
        //(Edit     [clip: MaybeClip]             cmd_todo!("\n\rtodo: clip: edit: {clip:?}"))
            //("edit"    [a: MaybeClip] Some(Self::Edit(a.unwrap())))
        todo!()
    },

});
