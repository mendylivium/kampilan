//! Boses ng mga malapit: mikropono -> Opus -> server -> mga nasa loob ng 45 m, humihina ayon sa layo.
use crate::Typing;
use crate::session::{GameMsg, Session};
use crate::settings::{Settings, Voice};
use crate::view::MainCam;
use bevy::prelude::*;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SizedSample};
use shared::Mode;
use shared::net::*;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}};
use unsafe_libopus::*;

pub const RATE: usize = 48_000;
/// 20 ms
pub const FRAME: usize = 960;
/// Ganito karaming naipon bago tumugtog, para hindi maputol-putol kapag hindi pantay ang dating.
const LEAD: usize = FRAME * 3;

struct Encoder(*mut OpusEncoder);
unsafe impl Send for Encoder {}
unsafe impl Sync for Encoder {}
impl Encoder {
    fn new() -> Option<Encoder> {
        let mut err = 0;
        // SAFETY: balido ang rate at bilang ng channel; sinusuri ang error bago gamitin
        unsafe {
            let e = opus_encoder_create(RATE as i32, 1, OPUS_APPLICATION_VOIP, &mut err);
            if err != OPUS_OK || e.is_null() {
                return None;
            }
            opus_encoder_ctl!(e, OPUS_SET_BITRATE_REQUEST, 24_000);
            opus_encoder_ctl!(e, OPUS_SET_INBAND_FEC_REQUEST, 1);
            opus_encoder_ctl!(e, OPUS_SET_PACKET_LOSS_PERC_REQUEST, 8);
            Some(Encoder(e))
        }
    }
    fn encode(&mut self, pcm: &[f32]) -> Vec<u8> {
        let mut out = vec![0u8; 300];
        // SAFETY: eksaktong FRAME ang haba ng pcm, at tama ang ibinigay na laki ng out
        let n = unsafe { opus_encode_float(self.0, pcm[..FRAME].as_ptr(), FRAME as i32, out.as_mut_ptr(), out.len() as i32) };
        out.truncate(n.max(0) as usize);
        out
    }
}
impl Drop for Encoder {
    fn drop(&mut self) {
        // SAFETY: galing sa opus_encoder_create at isang beses lang binubura
        unsafe { opus_encoder_destroy(self.0) }
    }
}
struct Decoder(*mut OpusDecoder);
unsafe impl Send for Decoder {}
unsafe impl Sync for Decoder {}
impl Decoder {
    fn new() -> Option<Decoder> {
        let mut err = 0;
        // SAFETY: gaya ng sa Encoder
        let d = unsafe { opus_decoder_create(RATE as i32, 1, &mut err) };
        (err == OPUS_OK && !d.is_null()).then_some(Decoder(d))
    }
    /// None = nawalang piraso; huhulaan ng Opus.
    fn decode(&mut self, data: Option<&[u8]>) -> Vec<f32> {
        // 120 ms ang pinakamahabang puwedeng laman ng isang packet
        let mut out = vec![0f32; FRAME * 6];
        let (p, n, size) = data.map_or((std::ptr::null(), 0, FRAME), |d| (d.as_ptr(), d.len() as i32, FRAME * 6));
        // SAFETY: tama ang laki ng out; sinusuri ng Opus ang laman ng packet
        let n = unsafe { opus_decode_float(&mut *self.0, p, n, out.as_mut_ptr(), size as i32, 0) };
        out.truncate(n.max(0) as usize);
        out
    }
}
impl Drop for Decoder {
    fn drop(&mut self) {
        // SAFETY: galing sa opus_decoder_create at isang beses lang binubura
        unsafe { opus_decoder_destroy(self.0) }
    }
}

struct Speaker {
    dec: Decoder,
    last: Option<u16>,
    pcm: VecDeque<f32>,
    playing: bool,
    /// Lakas sa kaliwa at kanan.
    gain: [f32; 2],
    now: [f32; 2],
    heard: f32,
}
#[derive(Default)]
struct Shared {
    mic: VecDeque<f32>,
    speakers: HashMap<u8, Speaker>,
    problem: Option<String>,
}
impl Shared {
    fn hear(&mut self, id: u8, seq: u16, data: &[u8]) {
        if !self.speakers.contains_key(&id) {
            let Some(dec) = Decoder::new() else { return };
            self.speakers.insert(id, Speaker { dec, last: None, pcm: VecDeque::new(), playing: false, gain: [0.0; 2], now: [0.0; 2], heard: 0.0 });
        }
        let s = self.speakers.get_mut(&id).unwrap();
        s.heard = 0.35;
        if let Some(l) = s.last {
            let gap = seq.wrapping_sub(l);
            if gap == 0 || gap > 0x8000 {
                return; // huli o doble
            }
            for _ in 1..gap.min(4) {
                let x = s.dec.decode(None);
                s.pcm.extend(x);
            }
        }
        s.last = Some(seq);
        let x = s.dec.decode(Some(data));
        s.pcm.extend(x);
        // huwag hayaang humaba ang pagkaantala
        while s.pcm.len() > RATE / 2 {
            s.pcm.drain(..FRAME);
        }
    }
    /// Punuin ang `out` (magkakasalit ang channel) sa bilis ng audio device.
    fn mix(&mut self, out: &mut [f32], channels: usize, rate: usize, at: &mut f64) {
        out.fill(0.0);
        let step = RATE as f64 / rate as f64;
        let mut end = *at;
        for s in self.speakers.values_mut() {
            if !s.playing && s.pcm.len() < LEAD {
                continue;
            }
            s.playing = true;
            let mut p = *at;
            for f in out.chunks_exact_mut(channels) {
                let i = p as usize;
                if i + 1 >= s.pcm.len() {
                    s.playing = false;
                    s.pcm.clear();
                    break;
                }
                let k = p.fract() as f32;
                let v = s.pcm[i] * (1.0 - k) + s.pcm[i + 1] * k;
                for c in 0..2 {
                    s.now[c] += (s.gain[c] - s.now[c]) * 0.002;
                }
                if channels == 1 {
                    f[0] += v * (s.now[0] + s.now[1]) * 0.5;
                } else {
                    f[0] += v * s.now[0];
                    f[1] += v * s.now[1];
                }
                p += step;
            }
            end = p;
            let n = (*at + step * (out.len() / channels) as f64) as usize;
            let n = n.min(s.pcm.len());
            s.pcm.drain(..n);
        }
        let _ = end;
        *at = (*at + step * (out.len() / channels) as f64).fract();
        for v in out {
            *v = (*v * 0.9).tanh();
        }
    }
}

#[derive(Resource)]
pub struct Talk {
    s: Arc<Mutex<Shared>>,
    want: Arc<AtomicBool>,
    enc: Option<Encoder>,
    seq: u16,
    /// Gaano pa katagal nagpapadala matapos bitawan ang V o tumahimik.
    hold: f32,
    pub talking: bool,
    pub deaf: bool,
    /// Mga naririnig ngayon.
    pub heard: Vec<u8>,
    pub problem: Option<String>,
    fake: Option<f32>,
}
impl Default for Talk {
    fn default() -> Self {
        Talk { s: default(), want: default(), enc: None, seq: 0, hold: 0.0, talking: false, deaf: false, heard: vec![], problem: None, fake: std::env::var("KMP_FAKE_MIC").is_ok().then_some(0.0) }
    }
}
impl Talk {
    /// Magbubukas lang ng mikropono habang nasa laban at hindi naka-Off ang boses.
    fn open(&mut self, on: bool) {
        if self.want.swap(on, Ordering::Relaxed) == on || !on {
            return;
        }
        let (s, want) = (self.s.clone(), self.want.clone());
        s.lock().unwrap().problem = None;
        std::thread::Builder::new().name("boses".into()).spawn(move || {
            let host = cpal::default_host();
            let fail = |m: &str| s.lock().unwrap().problem = Some(m.into());
            let mic = host.default_input_device().and_then(|d| {
                let c = d.default_input_config().ok()?;
                let s = s.clone();
                match c.sample_format() {
                    cpal::SampleFormat::F32 => listen::<f32>(&d, c.into(), s),
                    cpal::SampleFormat::I16 => listen::<i16>(&d, c.into(), s),
                    cpal::SampleFormat::U16 => listen::<u16>(&d, c.into(), s),
                    cpal::SampleFormat::I32 => listen::<i32>(&d, c.into(), s),
                    cpal::SampleFormat::U8 => listen::<u8>(&d, c.into(), s),
                    _ => None,
                }
            });
            if mic.is_none() {
                fail("Walang mikropono; makakarinig ka pa rin");
            }
            let out = host.default_output_device().and_then(|d| {
                let c = d.default_output_config().ok()?;
                let s = s.clone();
                match c.sample_format() {
                    cpal::SampleFormat::F32 => speak::<f32>(&d, c.into(), s),
                    cpal::SampleFormat::I16 => speak::<i16>(&d, c.into(), s),
                    cpal::SampleFormat::U16 => speak::<u16>(&d, c.into(), s),
                    cpal::SampleFormat::I32 => speak::<i32>(&d, c.into(), s),
                    cpal::SampleFormat::U8 => speak::<u8>(&d, c.into(), s),
                    _ => None,
                }
            });
            if out.is_none() {
                fail("Walang speaker para sa boses");
            }
            while want.load(Ordering::Relaxed) {
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        }).ok();
    }
}

fn listen<T: SizedSample>(d: &cpal::Device, c: cpal::StreamConfig, s: Arc<Mutex<Shared>>) -> Option<cpal::Stream>
where
    f32: FromSample<T>,
{
    let (ch, step) = (c.channels as usize, RATE as f64 / f64::from(c.sample_rate));
    let (mut at, mut last) = (0f64, 0f32);
    let st = d.build_input_stream(&c, move |x: &[T], _: &cpal::InputCallbackInfo| {
        let mut s = s.lock().unwrap();
        for f in x.chunks_exact(ch) {
            let v = f.iter().map(|v| f32::from_sample(*v)).sum::<f32>() / ch as f32;
            // tuwirang interpolation papuntang 48 kHz
            at += step;
            while at >= 1.0 {
                at -= 1.0;
                let k = 1.0 - (at / step).min(1.0) as f32;
                s.mic.push_back(last + (v - last) * k);
            }
            last = v;
        }
        while s.mic.len() > RATE / 2 {
            s.mic.drain(..FRAME);
        }
    }, |_| {}, None).ok()?;
    st.play().ok()?;
    Some(st)
}
fn speak<T: SizedSample + FromSample<f32>>(d: &cpal::Device, c: cpal::StreamConfig, s: Arc<Mutex<Shared>>) -> Option<cpal::Stream> {
    let (ch, rate) = (c.channels as usize, c.sample_rate as usize);
    let (mut buf, mut at) = (vec![], 0f64);
    let st = d.build_output_stream(&c, move |x: &mut [T], _: &cpal::OutputCallbackInfo| {
        buf.resize(x.len(), 0.0);
        s.lock().unwrap().mix(&mut buf, ch, rate, &mut at);
        for (o, v) in x.iter_mut().zip(&buf) {
            *o = T::from_sample(*v);
        }
    }, |_| {}, None).ok()?;
    st.play().ok()?;
    Some(st)
}

/// Lakas sa bawat tainga ayon sa layo at direksyon.
fn ears(at: Vec3, ear: &GlobalTransform) -> [f32; 2] {
    let d = at - ear.translation();
    let far = d.length();
    let v = ((1.0 - far / VOICE_R).clamp(0.0, 1.0)).powf(0.7) / (1.0 + (far / 22.0).powi(2)) * 1.5;
    let side = d.normalize_or_zero().dot(ear.right().as_vec3()) * (far / 2.0).min(1.0);
    [v * (1.0 - 0.7 * side.max(0.0)), v * (1.0 + 0.7 * side.min(0.0))]
}

pub fn update(mut t: ResMut<Talk>, session: Option<ResMut<Session>>, set: Res<Settings>, keys: Res<ButtonInput<KeyCode>>, typing: Res<Typing>, time: Res<Time<Real>>, mut msgs: MessageReader<GameMsg>, cam: Query<&GlobalTransform, With<MainCam>>) {
    let t = &mut *t;
    let Some(mut s) = session else {
        msgs.clear();
        t.open(false);
        t.s.lock().unwrap().speakers.clear();
        (t.talking, t.heard) = (false, vec![]);
        return;
    };
    let dt = time.delta_secs();
    t.open(set.voice != Voice::Off);
    if keys.just_pressed(KeyCode::KeyN) && !typing.chat {
        t.deaf = !t.deaf;
    }
    let me = s.me;
    let ear = cam.single().copied().unwrap_or_default();
    let mut frames = vec![];
    {
        let mut x = t.s.lock().unwrap();
        for m in msgs.read() {
            match m {
                GameMsg::Net(ServerMsg::Voice { id, seq, data }) if set.voice != Voice::Off && !t.deaf => x.hear(*id, *seq, data),
                GameMsg::Net(ServerMsg::Left(id)) => drop(x.speakers.remove(id)),
                _ => {}
            }
        }
        t.heard.clear();
        for (id, k) in &mut x.speakers {
            k.heard -= dt;
            if k.heard > 0.0 {
                t.heard.push(*id);
            }
            let at = s.remotes.get(id).and_then(|r| r.now).map_or(ear.translation(), |v| v.pos + Vec3::Y * 1.6);
            // sa loob ng eroplano: pare-parehong malapit
            let at = if me.is_some_and(|m| m.mode == Mode::Plane) { ear.translation() } else { at };
            k.gain = ears(at, &ear).map(|v| if t.deaf { 0.0 } else { v * set.voice_vol * set.volume.max(0.05) });
        }
        t.problem = x.problem.clone();
        if let Some(p) = &mut t.fake {
            // pampasubok kapag walang mikropono: parang patinig na nagbabago ang tono
            for _ in 0..(dt.min(0.1) * RATE as f32) as usize {
                *p += 1.0 / RATE as f32;
                let f = 140.0 + 30.0 * (*p * 5.0).sin();
                let v: f32 = (1..9).map(|k| (std::f32::consts::TAU * f * k as f32 * *p).sin() / k as f32).sum();
                x.mic.push_back(v * 0.18 * ((*p * 7.0).sin() * 0.5 + 0.5));
            }
        }
        while x.mic.len() >= FRAME {
            frames.push(x.mic.drain(..FRAME).collect::<Vec<f32>>());
        }
    }
    t.hold -= dt;
    let can = me.is_some() && !typing.chat;
    let key = can && keys.pressed(KeyCode::KeyV) || t.fake.is_some();
    if set.voice == Voice::Push && key {
        t.hold = 0.2;
    }
    for f in frames {
        if set.voice == Voice::Open && can && (f.iter().map(|v| v * v).sum::<f32>() / FRAME as f32).sqrt() > 0.012 {
            t.hold = 0.35;
        }
        if t.hold <= 0.0 || set.voice == Voice::Off {
            continue;
        }
        if t.enc.is_none() {
            t.enc = Encoder::new();
        }
        let Some(e) = &mut t.enc else { continue };
        let data = e.encode(&f);
        t.seq = t.seq.wrapping_add(1);
        if data.len() > 2 {
            s.send_fast(ClientMsg::Voice { seq: t.seq, data });
        }
    }
    t.talking = t.hold > 0.0 && set.voice != Voice::Off;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tone(n: usize) -> Vec<f32> {
        (0..FRAME).map(|i| (std::f32::consts::TAU * 300.0 * (n * FRAME + i) as f32 / RATE as f32).sin() * 0.4).collect()
    }
    /// Lakas ng isang dalas sa isang signal.
    fn power(x: &[f32], f: f32, rate: f32) -> f32 {
        let (mut a, mut b) = (0.0, 0.0);
        for (i, v) in x.iter().enumerate() {
            let p = std::f32::consts::TAU * f * i as f32 / rate;
            a += v * p.cos();
            b += v * p.sin();
        }
        (a * a + b * b).sqrt() / x.len() as f32 * 2.0
    }
    #[test]
    fn voice_survives_loss_and_other_rates() {
        for rate in [44_100, 48_000, 96_000] {
            let (mut e, mut s, mut at) = (Encoder::new().unwrap(), Shared::default(), 0.0);
            let mut heard = vec![];
            let mut bytes = 0;
            for n in 0..100u16 {
                let d = e.encode(&tone(n as usize));
                bytes += d.len();
                if n % 17 != 5 {
                    s.hear(3, n, &d);
                }
                if let Some(k) = s.speakers.get_mut(&3) {
                    k.gain = [0.2, 0.9];
                }
                let mut out = vec![0.0; rate / 50 * 2];
                s.mix(&mut out, 2, rate, &mut at);
                heard.extend(out);
            }
            assert!(bytes / 2 < 5000, "{bytes} bytes sa 2 segundo");
            let half = heard.len() / 4 * 2;
            let (l, r): (Vec<f32>, Vec<f32>) = heard[half..].chunks_exact(2).map(|c| (c[0], c[1])).unzip();
            let (l, r) = (power(&l, 300.0, rate as f32), power(&r, 300.0, rate as f32));
            assert!(r > 0.15 && l > 0.03 && r > l * 2.5, "{rate}: {l} {r}");
        }
    }
    #[test]
    fn bad_packets_do_not_crash() {
        let mut s = Shared::default();
        for n in 0..400u16 {
            let d: Vec<u8> = (0..n % 300).map(|i| (i as u32 * 7919 + n as u32 * 104_729) as u8).collect();
            s.hear(1, n, &d);
        }
    }
    #[test]
    fn fades_with_distance() {
        let ear = GlobalTransform::default();
        let v = |x: f32| ears(Vec3::new(x, 0.0, 0.0), &ear);
        assert!(v(2.0)[1] > v(15.0)[1] && v(15.0)[1] > v(40.0)[1] && v(46.0) == [0.0, 0.0]);
        assert!(v(10.0)[1] > v(10.0)[0] * 2.0);
    }
}
