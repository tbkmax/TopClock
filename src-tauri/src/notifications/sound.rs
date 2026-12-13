use std::sync::Mutex;

static SOUND_LOCK: Mutex<()> = Mutex::new(());

pub(super) fn play_sound(kind: &str) {
    let kind = kind.to_owned();
    std::thread::spawn(move || {
        let _guard = SOUND_LOCK.lock().unwrap();
        let (frequencies, duration) = match kind.as_str() {
            "pulse" => (&[550.0, 550.0, 550.0][..], 95),
            "bell" => (&[880.0, 660.0][..], 190),
            _ => (&[660.0, 880.0][..], 150),
        };
        let samples_per_tone = 16_000usize * duration / 1000;
        let mut data = Vec::with_capacity(44 + samples_per_tone * frequencies.len() * 2);
        let byte_count = (samples_per_tone * frequencies.len() * 2) as u32;
        data.extend_from_slice(b"RIFF");
        data.extend_from_slice(&(36 + byte_count).to_le_bytes());
        data.extend_from_slice(b"WAVEfmt ");
        data.extend_from_slice(&16u32.to_le_bytes());
        data.extend_from_slice(&1u16.to_le_bytes());
        data.extend_from_slice(&1u16.to_le_bytes());
        data.extend_from_slice(&16_000u32.to_le_bytes());
        data.extend_from_slice(&32_000u32.to_le_bytes());
        data.extend_from_slice(&2u16.to_le_bytes());
        data.extend_from_slice(&16u16.to_le_bytes());
        data.extend_from_slice(b"data");
        data.extend_from_slice(&byte_count.to_le_bytes());
        for frequency in frequencies {
            for i in 0..samples_per_tone {
                let envelope = (i.min(samples_per_tone - i - 1) as f64 / 320.0).min(1.0);
                let phase = 2.0 * std::f64::consts::PI * frequency * i as f64 / 16_000.0;
                let sample = (phase.sin() * envelope * 6000.0) as i16;
                data.extend_from_slice(&sample.to_le_bytes());
            }
        }
        #[cfg(windows)]
        unsafe {
            let _ = PlaySoundW(
                data.as_ptr() as *const u16,
                std::ptr::null_mut(),
                0x0004 | 0x0002,
            );
        }
    });
}

#[cfg(windows)]
#[link(name = "winmm")]
extern "system" {
    fn PlaySoundW(sound: *const u16, module: *mut std::ffi::c_void, flags: u32) -> i32;
}
