#![cfg(test)]

#[test]
fn test_midi_frames () {
    let beats  = 4;
    let steps  = 16;
    let bpm    = 120;
    let rate   = 44100;                 // Hz
    let frame  = 1f64 / rate as f64;    // msec
    let buf    = 512;                   // frames
    let t_beat = 60.0 / bpm as f64;     // msec
    let t_loop = t_beat * beats as f64; // msec
    let t_step = t_beat / steps as f64; // msec

    let assign = |chunk: usize| {
        let start = chunk * buf; // frames
        let end   = (chunk + 1) * buf; // frames
        println!("{chunk}: {start} .. {end}");
        let mut steps: Vec<(usize, usize, f64)> = vec![];
        for frame_index in start..end {
            let frame_msec = frame_index as f64 * frame;
            let offset = (frame_msec * 1000.0) % (t_step * 1000.0);
            if offset < 0.1 {
                let time = frame_index - start;
                let step_index = (frame_msec % t_loop / t_step) as usize;
                println!("{chunk}: {frame_index} ({time}) -> {step_index} ({frame_msec} % {t_step} = {offset})");
                steps.push((time, step_index, offset));
            }
        }
        steps
    };

    for chunk in 0..10 {
        let chunk = assign(chunk);
        //println!("{chunk} {:#?}", assign(chunk));
    }
}

#[test]
fn test_midi_frames_2 () {
    let beats  = 4;
    let steps  = 16;
    let bpm    = 120;
    let rate   = 44100;                 // Hz
    let frame  = 1f64 / rate as f64;    // msec
    let buf    = 512;                   // frames
    let t_beat = 60.0 / bpm as f64;     // msec
    let t_loop = t_beat * beats as f64; // msec
    let t_step = t_beat / steps as f64; // msec
    let mut step_frames = vec![];
    for step in 0..beats*steps {
        let step_index = (step as f64 * t_step / frame) as usize;
        step_frames.push(step_index);
    }
    let loop_frames = (t_loop*rate as f64) as usize;
    let mut frame_steps: Vec<Option<usize>> = vec![None;loop_frames];
    for (index, frame) in step_frames.iter().enumerate() {
        println!("{index} {frame}");
        frame_steps[*frame] = Some(index);
    }
    let assign = |chunk: usize| {
        let (start, end) = (chunk * buf, (chunk + 1) * buf); // frames
        let (start_looped, end_looped) = (start % loop_frames, end % loop_frames);
        println!("{chunk}: {start} .. {end} ({start_looped} .. {end_looped})");
        let mut steps: Vec<Option<usize>> = vec![None;buf];
        for frame in 0..buf {
            let value = frame_steps[(start_looped + frame) as usize % loop_frames];
            if value.is_some() { println!("{frame:03} = {value:?}, ") };
            steps[frame as usize] = value;
        }
        steps
    };
    for chunk in 0..1000 {
        let chunk = assign(chunk);
        //println!("{chunk} {:#?}", assign(chunk));
    }
}
