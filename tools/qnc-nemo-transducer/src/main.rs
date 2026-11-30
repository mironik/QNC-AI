//! The transducer of an NVIDIA NeMo FastConformer-Hybrid model as the folder sherpa-onnx reads
//! (user 2026-11-30: "probaj Transducer izlaz"; "trebamo rust"): `encoder.onnx`, `decoder.onnx`,
//! `joiner.onnx`, `tokens.txt`. A hybrid model has one encoder and two ways out of it; its ONNX
//! exports carry the CTC one only. The encoder is that export with what the encoder gives as the
//! graph's output instead of the CTC head; the decoder (an embedding and one LSTM) and the joiner
//! (three linear layers) are written here from the weights in the model's `.nemo` checkpoint.
//! Reads the checkpoint and the export, writes only the folder it is given.
//!
//! Usage: qnc-nemo-transducer export MODEL.nemo CTC_MODEL.onnx TOKENS.txt OUT_FOLDER
//!        qnc-nemo-transducer inspect MODEL.onnx [PART_OF_A_NODE]

mod onnx;
mod proto;

use onnx::{Dim, Graph};
use proto::Message;
use std::{collections::HashMap, path::Path};

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["inspect", model, rest @ ..] => inspect(model, rest.first().copied()),
        ["export", nemo, ctc, tokens, out] => export(Path::new(nemo), Path::new(ctc), Path::new(tokens), Path::new(out)),
        _ => Err("usage: qnc-nemo-transducer export MODEL.nemo CTC_MODEL.onnx TOKENS.txt OUT_FOLDER | inspect MODEL.onnx [PART]".into()),
    }
}

/// A tensor of the checkpoint: its dimensions and its numbers.
type Weights = HashMap<String, (Vec<usize>, Vec<f32>)>;

/// The file `name` of the tar archive `archive`.
fn tar_file<'a>(archive: &'a [u8], name: &str) -> Result<&'a [u8], String> {
    let mut at = 0;
    while at + 512 <= archive.len() {
        let header = &archive[at..at + 512];
        if header.iter().all(|byte| *byte == 0) {
            break;
        }
        let field = |from: usize, to: usize| String::from_utf8_lossy(&header[from..to]).trim_matches(|c: char| c == '\0' || c == ' ').to_string();
        let size = usize::from_str_radix(&field(124, 136), 8).map_err(|_| "the checkpoint is not a tar archive")?;
        if field(0, 100).trim_start_matches("./") == name {
            return archive.get(at + 512..at + 512 + size).ok_or_else(|| "the checkpoint ends inside a file".to_string());
        }
        at += 512 + size.div_ceil(512) * 512;
    }
    Err(format!("the checkpoint has no {name}"))
}

/// The weights of the decoder and the joint in the checkpoint `nemo`.
fn weights(nemo: &Path, out: &Path) -> Result<Weights, String> {
    let archive = std::fs::read(nemo).map_err(|e| format!("{}: {e}", nemo.display()))?;
    // The weights are a file of the archive; their reader takes a file.
    let unpacked = out.join("model_weights.ckpt.tmp");
    std::fs::write(&unpacked, tar_file(&archive, "model_weights.ckpt")?).map_err(|e| e.to_string())?;
    drop(archive);
    let read = candle_core::pickle::read_all(&unpacked).map_err(|e| e.to_string());
    let _ = std::fs::remove_file(&unpacked);
    let mut found = Weights::new();
    for (name, tensor) in read? {
        if name.starts_with("decoder.") || name.starts_with("joint.") {
            let numbers = tensor.flatten_all().and_then(|flat| flat.to_dtype(candle_core::DType::F32)).and_then(|flat| flat.to_vec1::<f32>()).map_err(|e| format!("{name}: {e}"))?;
            println!("  {name} {:?}", tensor.dims());
            found.insert(name, (tensor.dims().to_vec(), numbers));
        }
    }
    Ok(found)
}

fn weight<'a>(weights: &'a Weights, name: &str, dims: &[usize]) -> Result<&'a [f32], String> {
    let (found, numbers) = weights.get(name).ok_or_else(|| format!("the checkpoint has no {name}"))?;
    if found != dims {
        return Err(format!("{name} is {found:?}, not {dims:?}"));
    }
    Ok(numbers)
}

/// The rows of a matrix as its columns: a linear layer's weight as the right side of MatMul.
fn turned(matrix: &[f32], rows: usize, columns: usize) -> Vec<f32> {
    let mut turned = vec![0.0; matrix.len()];
    for row in 0..rows {
        for column in 0..columns {
            turned[column * rows + row] = matrix[row * columns + column];
        }
    }
    turned
}

/// The four gates of a PyTorch LSTM tensor (input, forget, cell, output; `gate` numbers each)
/// in ONNX's order (input, output, forget, cell).
fn gates(tensor: &[f32], gate: usize) -> Vec<f32> {
    [0, 3, 1, 2].iter().flat_map(|g| tensor[g * gate..(g + 1) * gate].iter().copied()).collect()
}

fn export(nemo: &Path, ctc: &Path, tokens: &Path, out: &Path) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    println!("weights of {}", nemo.display());
    let weights = weights(nemo, out)?;
    let embed = weights.get("decoder.prediction.embed.weight").ok_or("the checkpoint has no decoder.prediction.embed.weight")?;
    let (rows, hidden) = (embed.0[0], embed.0[1]);
    let vocabulary = rows - 1;
    let joint = weights.get("joint.enc.weight").ok_or("the checkpoint has no joint.enc.weight")?;
    let (joined, encoded) = (joint.0[0], joint.0[1]);
    println!("vocabulary {vocabulary}, prediction {hidden}, joint {joined}, encoder {encoded}");

    // The decoder: the token before as its embedding through one LSTM.
    let lstm = "decoder.prediction.dec_rnn.lstm";
    let ih = weight(&weights, &format!("{lstm}.weight_ih_l0"), &[4 * hidden, hidden])?;
    let hh = weight(&weights, &format!("{lstm}.weight_hh_l0"), &[4 * hidden, hidden])?;
    let bias: Vec<f32> = [format!("{lstm}.bias_ih_l0"), format!("{lstm}.bias_hh_l0")]
        .iter()
        .map(|name| weight(&weights, name, &[4 * hidden]).map(|bias| gates(bias, hidden)))
        .collect::<Result<Vec<_>, _>>()?
        .concat();
    if weights.contains_key(&format!("{lstm}.weight_ih_l1")) {
        return Err("the prediction network has more than one layer: not written here".into());
    }
    let state = |name: &str| onnx::value(name, onnx::FLOAT, &[Dim::Is(1), Dim::Named("B"), Dim::Is(hidden as u64)]);
    let decoder = Graph {
        name: "decoder",
        nodes: vec![
            onnx::node("Gather", "embed", &["embed", "targets"], &["embedded"], vec![]),
            onnx::node("Transpose", "time_first", &["embedded"], &["steps"], vec![onnx::ints("perm", &[1, 0, 2])]),
            onnx::node("LSTM", "lstm", &["steps", "lstm_w", "lstm_r", "lstm_b", "", "states.1", "states.c"], &["heard", "states", "states_c"], vec![onnx::int("hidden_size", hidden as i64)]),
            onnx::node("Squeeze", "one_direction", &["heard", "direction"], &["said"], vec![]),
            onnx::node("Transpose", "time_last", &["said"], &["outputs"], vec![onnx::ints("perm", &[1, 2, 0])]),
            onnx::node("Identity", "lengths", &["target_length"], &["prednet_lengths"], vec![]),
        ],
        kept: vec![
            onnx::floats("embed", &[rows, hidden], &embed.1),
            onnx::floats("lstm_w", &[1, 4 * hidden, hidden], &gates(ih, hidden * hidden)),
            onnx::floats("lstm_r", &[1, 4 * hidden, hidden], &gates(hh, hidden * hidden)),
            onnx::floats("lstm_b", &[1, 8 * hidden], &bias),
            onnx::longs("direction", &[1]),
        ],
        inputs: vec![
            onnx::value("targets", onnx::INT32, &[Dim::Named("B"), Dim::Named("U")]),
            onnx::value("target_length", onnx::INT32, &[Dim::Named("B")]),
            state("states.1"),
            state("states.c"),
        ],
        outputs: vec![
            onnx::value("outputs", onnx::FLOAT, &[Dim::Named("B"), Dim::Is(hidden as u64), Dim::Named("U")]),
            onnx::value("prednet_lengths", onnx::INT32, &[Dim::Named("B")]),
            state("states"),
            state("states_c"),
        ],
    };
    write(out, "decoder.onnx", onnx::model(decoder.message()))?;

    // The joiner: what the encoder gives and what the decoder gives, added and read as tokens.
    let last = weight(&weights, "joint.joint_net.2.weight", &[rows, joined])?;
    let joiner = Graph {
        name: "joiner",
        nodes: vec![
            onnx::node("Transpose", "enc_last", &["encoder_outputs"], &["enc_t"], vec![onnx::ints("perm", &[0, 2, 1])]),
            onnx::node("MatMul", "enc_mul", &["enc_t", "enc_w"], &["enc_m"], vec![]),
            onnx::node("Add", "enc_add", &["enc_m", "enc_b"], &["enc_a"], vec![]),
            onnx::node("Unsqueeze", "enc_wide", &["enc_a", "axis_u"], &["enc_u"], vec![]),
            onnx::node("Transpose", "pred_last", &["decoder_outputs"], &["pred_t"], vec![onnx::ints("perm", &[0, 2, 1])]),
            onnx::node("MatMul", "pred_mul", &["pred_t", "pred_w"], &["pred_m"], vec![]),
            onnx::node("Add", "pred_add", &["pred_m", "pred_b"], &["pred_a"], vec![]),
            onnx::node("Unsqueeze", "pred_wide", &["pred_a", "axis_t"], &["pred_u"], vec![]),
            onnx::node("Add", "joined", &["enc_u", "pred_u"], &["sum"], vec![]),
            onnx::node("Relu", "relu", &["sum"], &["active"], vec![]),
            onnx::node("MatMul", "last_mul", &["active", "last_w"], &["last_m"], vec![]),
            onnx::node("Add", "last_add", &["last_m", "last_b"], &["outputs"], vec![]),
        ],
        kept: vec![
            onnx::floats("enc_w", &[encoded, joined], &turned(&joint.1, joined, encoded)),
            onnx::floats("enc_b", &[joined], weight(&weights, "joint.enc.bias", &[joined])?),
            onnx::floats("pred_w", &[hidden, joined], &turned(weight(&weights, "joint.pred.weight", &[joined, hidden])?, joined, hidden)),
            onnx::floats("pred_b", &[joined], weight(&weights, "joint.pred.bias", &[joined])?),
            onnx::floats("last_w", &[joined, rows], &turned(last, rows, joined)),
            onnx::floats("last_b", &[rows], weight(&weights, "joint.joint_net.2.bias", &[rows])?),
            onnx::longs("axis_u", &[2]),
            onnx::longs("axis_t", &[1]),
        ],
        inputs: vec![
            onnx::value("encoder_outputs", onnx::FLOAT, &[Dim::Named("B"), Dim::Is(encoded as u64), Dim::Named("T")]),
            onnx::value("decoder_outputs", onnx::FLOAT, &[Dim::Named("B"), Dim::Is(hidden as u64), Dim::Named("U")]),
        ],
        outputs: vec![onnx::value("outputs", onnx::FLOAT, &[Dim::Named("B"), Dim::Named("T"), Dim::Named("U"), Dim::Is(rows as u64)])],
    };
    write(out, "joiner.onnx", onnx::model(joiner.message()))?;

    // The encoder: the CTC export giving what its encoder gives, and how many frames of it.
    println!("encoder of {}", ctc.display());
    let bytes = std::fs::read(ctc).map_err(|e| format!("{}: {e}", ctc.display()))?;
    let mut model = Message::default();
    for field in proto::fields(&bytes)? {
        if field.number != 7 {
            // Its own metadata goes; sherpa-onnx's is written below.
            if field.number != 14 {
                model = model.field(&field);
            }
            continue;
        }
        let parts = proto::fields(field.bytes)?;
        let mut encoder_gives = None;
        for part in parts.iter().filter(|part| part.number == 1) {
            let node = proto::fields(part.bytes)?;
            let texts = |number: u32| node.iter().filter(|f| f.number == number).map(|f| proto::text(f.bytes)).collect::<Vec<_>>();
            if texts(4) == ["Conv"] && texts(1).iter().any(|input| input.starts_with("ctc_decoder")) {
                encoder_gives = texts(1).into_iter().next();
            }
        }
        let encoder_gives = encoder_gives.ok_or("the export has no CTC head to cut")?;
        println!("  the encoder gives {encoder_gives}");
        let mut graph = Message::default();
        for part in parts.iter().filter(|part| part.number != 12) {
            graph = graph.field(part);
        }
        // One sound at a time: the frames of the one in the batch.
        graph = graph
            .message(1, onnx::node("Shape", "encoded_frames", &[&encoder_gives], &["encoded_lengths"], vec![onnx::int("start", 2), onnx::int("end", 3)]))
            .message(12, onnx::value(&encoder_gives, onnx::FLOAT, &[Dim::Named("B"), Dim::Is(encoded as u64), Dim::Named("T")]))
            .message(12, onnx::value("encoded_lengths", onnx::INT64, &[Dim::Named("B")]));
        model = model.message(7, graph);
    }
    for (key, value) in [
        ("vocab_size", vocabulary.to_string()),
        ("normalize_type", "per_feature".to_string()),
        ("pred_rnn_layers", "1".to_string()),
        ("pred_hidden", hidden.to_string()),
        ("subsampling_factor", "8".to_string()),
        ("model_type", "EncDecHybridRNNTCTCBPEModel".to_string()),
        ("version", "1".to_string()),
        ("model_author", "NeMo".to_string()),
        ("url", "https://huggingface.co/nvidia/stt_hr_fastconformer_hybrid_large_pc".to_string()),
        ("comment", "Only the transducer branch; made by qnc-nemo-transducer".to_string()),
        ("feat_dim", "80".to_string()),
    ] {
        model = model.message(14, onnx::metadata(key, &value));
    }
    write(out, "encoder.onnx", model)?;
    std::fs::copy(tokens, out.join("tokens.txt")).map_err(|e| format!("{}: {e}", tokens.display()))?;
    println!("written {}", out.display());
    Ok(())
}

fn write(out: &Path, name: &str, model: Message) -> Result<(), String> {
    std::fs::write(out.join(name), &model.0).map_err(|e| format!("{name}: {e}"))?;
    println!("  {name} {} bytes", model.0.len());
    Ok(())
}

/// What the graph of an ONNX file takes and gives, its metadata and its first and last nodes, or
/// the nodes with `part` in them.
fn inspect(path: &str, part: Option<&str>) -> Result<(), String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    for field in proto::fields(&bytes)? {
        match field.number {
            7 => {
                let graph = proto::fields(field.bytes)?;
                let nodes: Vec<_> = graph.iter().filter(|f| f.number == 1).collect();
                println!("{} nodes, {} initializers", nodes.len(), graph.iter().filter(|f| f.number == 5).count());
                for (what, number) in [("input", 11), ("output", 12)] {
                    for value in graph.iter().filter(|f| f.number == number) {
                        let name = proto::fields(value.bytes)?.iter().find(|f| f.number == 1).map(|f| proto::text(f.bytes)).unwrap_or_default();
                        println!("{what} {name}");
                    }
                }
                let show = |node: &proto::Field<'_>| -> Result<(), String> {
                    let parts = proto::fields(node.bytes)?;
                    let of = |number: u32| parts.iter().filter(|f| f.number == number).map(|f| proto::text(f.bytes)).collect::<Vec<_>>().join(", ");
                    println!("  {} [{}] ({}) -> ({})", of(4), of(3), of(1), of(2));
                    Ok(())
                };
                if let Some(part) = part {
                    for node in nodes.iter().filter(|node| proto::text(node.bytes).contains(part)) {
                        show(node)?;
                    }
                    continue;
                }
                println!("first nodes:");
                for node in nodes.iter().take(8) {
                    show(node)?;
                }
                println!("last nodes:");
                for node in nodes.iter().skip(nodes.len().saturating_sub(8)) {
                    show(node)?;
                }
            }
            8 => println!("opset {:?}", proto::fields(field.bytes)?.iter().map(|f| (f.number, f.value, proto::text(f.bytes))).collect::<Vec<_>>()),
            14 => println!("metadata {:?}", proto::fields(field.bytes)?.iter().map(|f| proto::text(f.bytes)).collect::<Vec<_>>()),
            1 => println!("ir_version {}", field.value),
            _ => {}
        }
    }
    Ok(())
}
