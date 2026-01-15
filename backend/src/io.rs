use std::{ffi::OsStr, path::Path};

use rayon::iter::{IntoParallelIterator, ParallelExtend, ParallelIterator};
use symphonia::core::{
    audio::{AudioBuffer, Signal},
    codecs::{CODEC_TYPE_NULL, Decoder, DecoderOptions},
    errors::Error,
    formats::{FormatOptions, FormatReader},
    io::MediaSourceStream,
    meta::MetadataOptions,
    probe::Hint,
};

use crate::{ComplexReal, Real};
pub struct SamplesInfo {
    pub samples: Vec<ComplexReal>,
    pub sample_rate: u32,
}

fn parse_extension(filepath: &str) -> Option<&str> {
    Path::new(filepath).extension().and_then(OsStr::to_str)
}

pub fn load_file(filepath: &str) -> Result<SamplesInfo, std::io::Error> {
    // Get the instantiated format reader.
    let mut format = get_format(filepath);

    // Find the first audio track with a known (decodeable) codec.
    let track = find_first_track(&format).expect("no supported audio tracks");
    // Use the default options for the decoder.
    let dec_opts: DecoderOptions = Default::default();
    let sample_rate = track.codec_params.sample_rate.map_or_else(
        || {
            Err(std::io::Error::other(
                "File does not have a specified sample rate, cannot proceed",
            ))
        },
        Ok,
    )?;

    // Create a decoder for the track.
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &dec_opts)
        .expect("unsupported codec");

    // Store the track identifier, it will be used to filter packets.
    let track_id = track.id;
    let mut samples: Vec<ComplexReal> = Vec::new();
    // The decode loop.
    loop {
        // Get the next packet from the media format.
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(Error::ResetRequired) => {
                // The track list has been changed. Re-examine it and create a new set of decoders,
                // then restart the decode loop. This is an advanced feature and it is not
                // unreasonable to consider this "the end." As of v0.5.0, the only usage of this is
                // for chained OGG physical streams.
                return Err(std::io::Error::new(
                    std::io::ErrorKind::Interrupted,
                    "Reset required",
                ));
            }
            Err(Error::IoError(err)) if err.kind() == std::io::ErrorKind::UnexpectedEof => {
                // Normal end of file — break out of the loop.
                break;
            }
            Err(err) => {
                // A unrecoverable error occured, halt decoding.
                return Err(std::io::Error::other(format!(
                    "Unrecoverable error: {}",
                    err
                )));
            }
        };

        // Consume any new metadata that has been read since the last packet.
        while !format.metadata().is_latest() {
            // Pop the old head of the metadata queue.
            format.metadata().pop();

            // Consume the new metadata at the head of the metadata queue.
        }

        // If the packet does not belong to the selected track, skip over it.
        if packet.track_id() != track_id {
            continue;
        }
        append_samples(&mut decoder, packet, &mut samples);
    }
    Ok(SamplesInfo {
        samples,
        sample_rate,
    })
}

fn get_format(filepath: &str) -> Box<dyn FormatReader> {
    // Open the media source.
    let src = std::fs::File::open(filepath).expect("failed to open media");

    // Create the media source stream.
    let mss = MediaSourceStream::new(Box::new(src), Default::default());

    // Create a probe hint using the file's extension. [Optional]
    let mut hint = Hint::new();

    // Unwrap has to be safe since we loaded the file
    let extension = parse_extension(filepath).unwrap();
    hint.with_extension(extension);

    // Use the default options for metadata and format readers.
    let meta_opts: MetadataOptions = Default::default();
    let fmt_opts: FormatOptions = Default::default();

    // Probe the media source.
    let probed = symphonia::default::get_probe()
        .format(&hint, mss, &fmt_opts, &meta_opts)
        .expect("unsupported format");
    probed.format
}

fn append_samples(
    decoder: &mut Box<dyn Decoder>,
    packet: symphonia::core::formats::Packet,
    samples: &mut Vec<ComplexReal>,
) {
    // Decode the packet into audio samples.
    match decoder.decode(&packet) {
        Ok(decoded) => {
            // FIXME Currently we just force the buffer into an f64 type
            let mut float_buffer: AudioBuffer<Real> = decoded.make_equivalent();
            decoded.convert(&mut float_buffer);
            // Not sure if this makes sense to do but lets try it
            samples.par_extend(
                float_buffer
                    .chan(0)
                    .into_par_iter()
                    .map(|s| <&Real as Into<ComplexReal>>::into(s)),
            );
        }
        Err(Error::IoError(_)) => {
            // The packet failed to decode due to an IO error, skip the packet.
        }
        Err(Error::DecodeError(_)) => {
            // The packet failed to decode due to invalid data, skip the packet.
        }
        Err(err) => {
            // An unrecoverable error occured, halt decoding.
            panic!("{}", err);
        }
    }
}
#[allow(clippy::borrowed_box)]
fn find_first_track(format: &Box<dyn FormatReader>) -> Option<&symphonia::core::formats::Track> {
    format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
}
