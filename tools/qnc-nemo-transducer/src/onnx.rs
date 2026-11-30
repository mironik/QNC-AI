//! The pieces of an ONNX model written by hand: tensors, values, nodes, a graph, a model.

use crate::proto::Message;

pub const FLOAT: u64 = 1;
pub const INT32: u64 = 6;
pub const INT64: u64 = 7;

/// A dimension of a value: a number, or a name for one not known.
pub enum Dim {
    Is(u64),
    Named(&'static str),
}

/// A float tensor kept in the model.
pub fn floats(name: &str, dims: &[usize], values: &[f32]) -> Message {
    let mut tensor = Message::default();
    for dim in dims {
        tensor = tensor.number(1, *dim as u64);
    }
    let raw: Vec<u8> = values.iter().flat_map(|value| value.to_le_bytes()).collect();
    tensor.number(2, FLOAT).string(8, name).bytes(9, &raw)
}

/// A tensor of whole numbers (int64) kept in the model.
pub fn longs(name: &str, values: &[i64]) -> Message {
    let raw: Vec<u8> = values.iter().flat_map(|value| value.to_le_bytes()).collect();
    Message::default().number(1, values.len() as u64).number(2, INT64).string(8, name).bytes(9, &raw)
}

/// A value the graph takes or gives.
pub fn value(name: &str, kind: u64, dims: &[Dim]) -> Message {
    let mut shape = Message::default();
    for dim in dims {
        shape = shape.message(
            1,
            match dim {
                Dim::Is(size) => Message::default().number(1, *size),
                Dim::Named(name) => Message::default().string(2, name),
            },
        );
    }
    let tensor = Message::default().number(1, kind).message(2, shape);
    Message::default().string(1, name).message(2, Message::default().message(1, tensor))
}

/// An attribute of a node that is one whole number.
pub fn int(name: &str, value: i64) -> Message {
    Message::default().string(1, name).number(3, value as u64).number(20, 2)
}

/// An attribute of a node that is several whole numbers.
pub fn ints(name: &str, values: &[i64]) -> Message {
    let mut attribute = Message::default().string(1, name);
    for value in values {
        attribute = attribute.number(8, *value as u64);
    }
    attribute.number(20, 7)
}

pub fn node(op: &str, name: &str, inputs: &[&str], outputs: &[&str], attributes: Vec<Message>) -> Message {
    let mut node = Message::default();
    for input in inputs {
        node = node.string(1, input);
    }
    for output in outputs {
        node = node.string(2, output);
    }
    node = node.string(3, name).string(4, op);
    for attribute in attributes {
        node = node.message(5, attribute);
    }
    node
}

/// One entry of a model's metadata.
pub fn metadata(key: &str, value: &str) -> Message {
    Message::default().string(1, key).string(2, value)
}

/// A whole model of `graph`, in the operator set the encoder uses.
pub fn model(graph: Message) -> Message {
    Message::default().number(1, 8).string(2, "qnc-nemo-transducer").message(7, graph).message(8, Message::default().string(1, "").number(2, 17))
}

pub struct Graph {
    pub name: &'static str,
    pub nodes: Vec<Message>,
    pub kept: Vec<Message>,
    pub inputs: Vec<Message>,
    pub outputs: Vec<Message>,
}

impl Graph {
    pub fn message(self) -> Message {
        let mut graph = Message::default();
        for node in self.nodes {
            graph = graph.message(1, node);
        }
        graph = graph.string(2, self.name);
        for kept in self.kept {
            graph = graph.message(5, kept);
        }
        for input in self.inputs {
            graph = graph.message(11, input);
        }
        for output in self.outputs {
            graph = graph.message(12, output);
        }
        graph
    }
}
