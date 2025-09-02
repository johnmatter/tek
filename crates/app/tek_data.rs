use crate::*;

dsl_ns!(App: Arc<str> {
    literal = |dsl|Ok(dsl.src()?.map(|x|x.into()));
});

dsl_ns!(App: ItemTheme {});

dsl_ns!(App: bool {
    word = |app| {
        ":mode/editor"         => app.project.editor.is_some(),
        ":focused/dialog"      => !matches!(app.dialog, Dialog::None),
        ":focused/message"     => matches!(app.dialog, Dialog::Message(..)),
        ":focused/add_device"  => matches!(app.dialog, Dialog::Device(..)),
        ":focused/browser"     => app.dialog.browser().is_some(),
        ":focused/pool/import" => matches!(app.pool.mode, Some(PoolMode::Import(..))),
        ":focused/pool/export" => matches!(app.pool.mode, Some(PoolMode::Export(..))),
        ":focused/pool/rename" => matches!(app.pool.mode, Some(PoolMode::Rename(..))),
        ":focused/pool/length" => matches!(app.pool.mode, Some(PoolMode::Length(..))),
        ":focused/clip"        => !app.editor_focused() && matches!(app.selection(),
            Selection::TrackClip{..}),
        ":focused/track"       => !app.editor_focused() && matches!(app.selection(),
            Selection::Track(..)),
        ":focused/scene"       => !app.editor_focused() && matches!(app.selection(),
            Selection::Scene(..)),
        ":focused/mix"         => !app.editor_focused() && matches!(app.selection(),
            Selection::Mix),
    };
});

dsl_ns!(App: Dialog {
    word = |app| {
        ":dialog/none"          => Dialog::None,
        ":dialog/options"       => Dialog::Options,
        ":dialog/device"        => Dialog::Device(0),
        ":dialog/device/prev"   => Dialog::Device(0),
        ":dialog/device/next"   => Dialog::Device(0),
        ":dialog/help"          => Dialog::Help(0),
        ":dialog/save"          => Dialog::Browse(BrowseTarget::SaveProject,
            Browse::new(None).unwrap().into()),
        ":dialog/load"          => Dialog::Browse(BrowseTarget::LoadProject,
            Browse::new(None).unwrap().into()),
        ":dialog/import/clip"   => Dialog::Browse(BrowseTarget::ImportClip(Default::default()),
            Browse::new(None).unwrap().into()),
        ":dialog/export/clip"   => Dialog::Browse(BrowseTarget::ExportClip(Default::default()),
            Browse::new(None).unwrap().into()),
        ":dialog/import/sample" => Dialog::Browse(BrowseTarget::ImportSample(Default::default()),
            Browse::new(None).unwrap().into()),
        ":dialog/export/sample" => Dialog::Browse(BrowseTarget::ExportSample(Default::default()),
            Browse::new(None).unwrap().into()),
    };
});

dsl_ns!(App: Selection {
    word = |app| {
        ":select/scene"      => app.selection().select_scene(app.tracks().len()),
        ":select/scene/next" => app.selection().select_scene_next(app.scenes().len()),
        ":select/scene/prev" => app.selection().select_scene_prev(),
        ":select/track"      => app.selection().select_track(app.tracks().len()),
        ":select/track/next" => app.selection().select_track_next(app.tracks().len()),
        ":select/track/prev" => app.selection().select_track_prev(),
    };
});

dsl_ns!(App: Color {
    word = |app| {
        ":color/bg" => Color::Rgb(28, 32, 36),
    };
    expr = |app| {
        "g"   (n: u8) => Color::Rgb(n, n, n),
        "rgb" (r: u8, g: u8, b: u8) => Color::Rgb(r, g, b),
    };
});

dsl_ns!(App: Option<u7> {
    word = |app| {
        ":editor/pitch" => Some(
            (app.editor().as_ref().map(|e|e.get_note_pos()).unwrap() as u8).into()
        )
    };
});

dsl_ns!(App: Option<usize> {
    word = |app| {
        ":selected/scene" => app.selection().scene(),
        ":selected/track" => app.selection().track(),
    };
});

dsl_ns!(App: Option<Arc<RwLock<MidiClip>>> {
    word = |app| {
        ":selected/clip" => if let Selection::TrackClip { track, scene } = app.selection() {
            app.scenes()[*scene].clips[*track].clone()
        } else {
            None
        }
    };
});

dsl_ns!(App: u8 {
    literal = |dsl|Ok(if let Some(src) = dsl.src()? {
        Some(to_number(src)? as u8)
    } else {
        None
    });
});

dsl_ns!(App: u16 {
    literal = |dsl|Ok(if let Some(src) = dsl.src()? {
        Some(to_number(src)? as u16)
    } else {
        None
    });
    word    = |app| {
        ":w/sidebar"       => app.project.w_sidebar(app.editor().is_some()),
        ":h/sample-detail" => 6.max(app.height() as u16 * 3 / 9),
    };
});

dsl_ns!(App: usize {
    literal = |dsl|Ok(if let Some(src) = dsl.src()? {
        Some(to_number(src)? as usize)
    } else {
        None
    });
    word    = |app| {
        ":scene-count"      => app.scenes().len(),
        ":track-count"      => app.tracks().len(),
        ":device-kind"      => app.dialog.device_kind().unwrap_or(0),
        ":device-kind/next" => app.dialog.device_kind_next().unwrap_or(0),
        ":device-kind/prev" => app.dialog.device_kind_prev().unwrap_or(0),
    };
});

dsl_ns!(App: isize {
    literal = |dsl|Ok(if let Some(src) = dsl.src()? {
        Some(to_number(src)? as isize)
    } else {
        None
    });
});
