//! Listens to the stream the music plays on, through the sound server. It asks for the stream of
//! Sonora or of the Soloist it runs by name, so neither the microphone nor another program is ever
//! heard.

use std::ffi::CString;
use std::io::{BufRead as _, BufReader, ErrorKind, Read as _};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, bail};
use pulseaudio::protocol::stream::{BufferAttr, StreamFlags};
use pulseaudio::protocol::{
    self, AuthParams, AuthReply, ChannelMap, ChannelVolume, Command, CreateRecordStreamReply,
    GetSinkInfo, Prop, Props, RecordStreamParams, SampleFormat, SampleSpec, SetClientNameReply,
    SinkInfo, SinkInputInfo, SinkInputInfoList,
};

use super::Beat;
use super::ear::{Ear, Lag, Leveller};

const RATE: u32 = 48_000;
const CHANNELS: usize = 2;
const FRAME: usize = CHANNELS * size_of::<f32>();
/// How many frames the server hands over at once, about 20 ms of them. A player asks for ten times
/// as many, which would show a beat long after it was heard.
const FRAGMENT: usize = 1024;
/// How often the stream that carries the music is looked for while none does, and checked for having
/// changed while one does.
const SEARCH: Duration = Duration::from_millis(500);
const CHECK: Duration = Duration::from_secs(2);
/// How long to wait for sound before taking it to have stopped.
const PATIENCE: Duration = Duration::from_millis(250);
/// How long the server may take to answer a question.
const ANSWER: Duration = Duration::from_secs(2);
/// The level under which a stream is silent, which a paused player sends for a while.
const HUSH: f32 = 1e-4;
/// How far earphones over Bluetooth play behind the server, about, which says nothing of it.
const WIRELESS: Duration = Duration::from_millis(150);
/// How the server names a Bluetooth output.
const BLUETOOTH: &str = "bluez";
/// The program that plays Spotify for Sonora.
const SOLOIST: &str = "soloist";
/// Has the stream count as part of the sound system, as an effect's own streams do, rather than as
/// a recording. Desktops light their microphone sign for a recording, and no microphone is on.
const MEDIA_CLASS: &str = "media.class";
const INTERNAL: &str = "Stream/Input/Audio/Internal";
/// How long a cookie is. A server that trusts everyone on the machine still wants one sent.
const COOKIE: usize = 256;

/// The stream that carries the music and the output it plays on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Source {
    input: u32,
    sink: u32,
}

/// A connection to the sound server.
struct Line {
    socket: BufReader<UnixStream>,
    version: u16,
    asked: u32,
}

/// Listens until nobody looks at the beat any more.
pub(super) fn run(beat: &Beat) {
    let mut complained = false;
    while !beat.retire() {
        if let Err(error) = listen(beat) {
            // it is tried again twice a second, which would fill the log
            match std::mem::replace(&mut complained, true) {
                true => log::debug!("beat: cannot listen to the music: {error:#}"),
                false => log::warn!("beat: cannot listen to the music: {error:#}"),
            }
        }
        beat.tell(0., false);
        std::thread::sleep(SEARCH);
    }
}

/// Looks for the stream that carries the music and follows it, from one to the next.
fn listen(beat: &Beat) -> Result<()> {
    let mut desk = Line::open()?;
    while beat.watched() {
        match desk.source()? {
            Some(source) => follow(beat, &mut desk, source)?,
            None => std::thread::sleep(SEARCH),
        }
        beat.tell(0., false);
    }
    Ok(())
}

/// Hears `source` out until it ends, moves to another output or stops carrying the music.
fn follow(beat: &Beat, desk: &mut Line, source: Source) -> Result<()> {
    let behind = match desk.wireless(source.sink)? {
        true => WIRELESS,
        false => Duration::ZERO,
    };
    let mut line = Line::open()?;
    line.capture(source.input)?;
    line.socket.get_ref().set_read_timeout(Some(PATIENCE))?;

    let mut ear = Ear::new(RATE);
    let mut leveller = Leveller::new(RATE);
    let mut lag = Lag::new(behind, RATE);
    let mut bytes = Vec::new();
    let mut checked = Instant::now();
    while beat.watched() {
        if checked.elapsed() >= CHECK {
            checked = Instant::now();
            if desk.source()? != Some(source) {
                return Ok(());
            }
        }
        if !line.waiting()? {
            beat.tell(0., false);
            continue;
        }
        let head = protocol::read_descriptor(&mut line.socket)?;
        if head.channel == u32::MAX {
            let (_, told) = Command::read_tag_prefixed(&mut line.socket, line.version)?;
            if let Command::RecordStreamKilled(_) = told {
                return Ok(());
            }
            continue;
        }
        bytes.resize(head.length as usize, 0);
        line.socket.read_exact(&mut bytes)?;
        let (mut punch, mut loudest) = (0., 0_f32);
        for frame in bytes.as_chunks::<FRAME>().0 {
            let [a, b, c, d, e, f, g, h] = *frame;
            let frame = lag.pass([
                f32::from_le_bytes([a, b, c, d]),
                f32::from_le_bytes([e, f, g, h]),
            ]);
            loudest = loudest.max(frame[0].abs()).max(frame[1].abs());
            let frame = leveller.level(frame);
            let felt = ear.hear(frame);
            punch = felt.punch;
            if felt.kick {
                beat.kick();
            }
        }
        beat.tell(punch, loudest > HUSH);
    }
    Ok(())
}

impl Line {
    fn open() -> Result<Self> {
        let path = pulseaudio::socket_path_from_env().context("cannot find the sound server")?;
        let socket = UnixStream::connect(path).context("cannot reach the sound server")?;
        socket.set_read_timeout(Some(ANSWER))?;
        let mut line = Self {
            socket: BufReader::new(socket),
            version: protocol::MAX_VERSION,
            asked: 0,
        };
        let cookie = pulseaudio::cookie_path_from_env()
            .and_then(|path| std::fs::read(path).ok())
            .unwrap_or_else(|| vec![0; COOKIE]);
        let auth = line.ask::<AuthReply>(&Command::Auth(AuthParams {
            version: protocol::MAX_VERSION,
            supports_shm: false,
            supports_memfd: false,
            cookie,
        }))?;
        line.version = auth.version.min(protocol::MAX_VERSION);
        let mut props = Props::new();
        props.set(Prop::ApplicationName, c"Lyrarc");
        line.ask::<SetClientNameReply>(&Command::SetClientName(props))?;
        Ok(line)
    }

    fn ask<R: protocol::CommandReply + protocol::TagStructRead>(
        &mut self,
        command: &Command,
    ) -> Result<R> {
        self.asked += 1;
        protocol::write_command_message(self.socket.get_mut(), self.asked, command, self.version)
            .context("cannot ask the sound server")?;
        let (answered, reply) = protocol::read_reply_message(&mut self.socket, self.version)
            .context("the sound server refused")?;
        match answered == self.asked {
            true => Ok(reply),
            false => bail!("the sound server answered something else"),
        }
    }

    /// The stream the music plays on now, if any does.
    fn source(&mut self) -> Result<Option<Source>> {
        let inputs = self.ask::<SinkInputInfoList>(&Command::GetSinkInputInfoList)?;
        Ok(pick(&inputs, std::process::id()))
    }

    /// Whether the output `sink` plays over Bluetooth.
    fn wireless(&mut self, sink: u32) -> Result<bool> {
        let info = self.ask::<SinkInfo>(&Command::GetSinkInfo(GetSinkInfo {
            index: Some(sink),
            name: None,
        }))?;
        Ok(info.name.to_string_lossy().contains(BLUETOOTH))
    }

    /// Has the server send what the stream `input` plays, and only that.
    fn capture(&mut self, input: u32) -> Result<()> {
        let mut props = Props::new();
        props.set(Prop::MediaName, c"Beat");
        props.set_bytes(
            CString::new(MEDIA_CLASS)?,
            CString::new(INTERNAL)?.into_bytes_with_nul(),
        );
        self.ask::<CreateRecordStreamReply>(&Command::CreateRecordStream(RecordStreamParams {
            sample_spec: SampleSpec {
                format: SampleFormat::Float32Le,
                channels: CHANNELS as u8,
                sample_rate: RATE,
            },
            channel_map: ChannelMap::stereo(),
            direct_on_input_index: Some(input),
            cvolume: Some(ChannelVolume::norm(CHANNELS as u8)),
            buffer_attr: BufferAttr {
                fragment_size: (FRAGMENT * FRAME) as u32,
                ..Default::default()
            },
            flags: StreamFlags {
                adjust_latency: true,
                no_move: true,
                ..Default::default()
            },
            props,
            ..Default::default()
        }))?;
        Ok(())
    }

    /// Whether the server sent something, waiting for `PATIENCE` at most.
    fn waiting(&mut self) -> Result<bool> {
        match self.socket.fill_buf() {
            Ok([]) => bail!("the sound server hung up"),
            Ok(_) => Ok(true),
            Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                Ok(false)
            }
            Err(error) => Err(error).context("cannot hear the sound server"),
        }
    }
}

/// The streams of other programs that play now, by the number the server gives each.
pub(super) fn others() -> Result<Vec<u32>> {
    let mut line = Line::open()?;
    let inputs = line.ask::<SinkInputInfoList>(&Command::GetSinkInputInfoList)?;
    Ok(foreign(&inputs, std::process::id()))
}

/// The streams out of `inputs` that play and carry none of the music, with Sonora's own process
/// being `own`.
fn foreign(inputs: &[SinkInputInfo], own: u32) -> Vec<u32> {
    let own = own.to_string();
    (inputs.iter())
        .filter(|input| !input.corked)
        .filter(|input| !says(input, Prop::ApplicationProcessBinary, SOLOIST))
        .filter(|input| !says(input, Prop::ApplicationProcessId, &own))
        .map(|input| input.index)
        .collect()
}

/// Whether the program behind a stream gives `wanted` for `prop`.
fn says(input: &SinkInputInfo, prop: Prop, wanted: &str) -> bool {
    (input.props.get(prop))
        .map(|value| value.strip_suffix(&[0]).unwrap_or(value))
        .is_some_and(|value| value == wanted.as_bytes())
}

/// Picks the stream that carries the music out of all that play: the one of Soloist, or the one of
/// Sonora itself, whose process is `own`.
fn pick(inputs: &[SinkInputInfo], own: u32) -> Option<Source> {
    let own = own.to_string();
    let playing = || inputs.iter().filter(|input| !input.corked);
    playing()
        .find(|input| says(input, Prop::ApplicationProcessBinary, SOLOIST))
        .or_else(|| playing().find(|input| says(input, Prop::ApplicationProcessId, &own)))
        .map(|input| Source {
            input: input.index,
            sink: input.sink_index,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(index: u32, binary: &str, process: &str, corked: bool) -> SinkInputInfo {
        let mut props = Props::new();
        props.set(
            Prop::ApplicationProcessBinary,
            CString::new(binary).expect("a plain name"),
        );
        props.set(
            Prop::ApplicationProcessId,
            CString::new(process).expect("a plain number"),
        );
        SinkInputInfo {
            index,
            sink_index: 1,
            corked,
            props,
            ..Default::default()
        }
    }

    #[test]
    fn hears_the_music_and_no_other_program() {
        let browser = input(3, "chrome", "50", false);
        let own = input(4, "sonora", "70", false);
        let picked = |inputs: &[SinkInputInfo]| pick(inputs, 70).map(|source| source.input);
        assert_eq!(picked(std::slice::from_ref(&browser)), None);
        assert_eq!(picked(&[browser.clone(), own.clone()]), Some(4));
        let soloist = input(5, "soloist", "71", false);
        assert_eq!(picked(&[own.clone(), soloist]), Some(5));
        // a paused Soloist leaves a local file to be heard
        let paused = input(5, "soloist", "71", true);
        assert_eq!(picked(&[browser, paused, own]), Some(4));
    }

    #[test]
    fn other_programs_are_those_that_play_something_else() {
        let inputs = [
            input(3, "chrome", "50", false),
            input(4, "sonora", "70", false),
            input(5, "soloist", "71", false),
            input(6, "firefox", "72", true),
        ];
        assert_eq!(foreign(&inputs, 70), [3]);
    }
}
