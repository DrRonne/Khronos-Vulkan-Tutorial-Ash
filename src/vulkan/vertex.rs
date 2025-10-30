use ash::vk;
use glm::{Vector2, Vector3, vec2, vec3};
use memoffset::offset_of;

pub const VERTICES: [Vertex; 8] = [
    // First square
    Vertex {
        pos: vec3(-0.5, -0.5, 0.0),
        color: vec3(1.0, 0.0, 0.0),
        tex_coord: vec2(1.0, 0.0),
    },
    Vertex {
        pos: vec3(0.5, -0.5, 0.0),
        color: vec3(0.0, 1.0, 0.0),
        tex_coord: vec2(0.0, 0.0),
    },
    Vertex {
        pos: vec3(0.5, 0.5, 0.0),
        color: vec3(0.0, 0.0, 1.0),
        tex_coord: vec2(0.0, 1.0),
    },
    Vertex {
        pos: vec3(-0.5, 0.5, 0.0),
        color: vec3(1.0, 0.0, 0.0),
        tex_coord: vec2(1.0, 1.0),
    },
    // Second square
    Vertex {
        pos: vec3(-0.5, -0.5, -0.5),
        color: vec3(1.0, 0.0, 0.0),
        tex_coord: vec2(1.0, 0.0),
    },
    Vertex {
        pos: vec3(0.5, -0.5, -0.5),
        color: vec3(0.0, 1.0, 0.0),
        tex_coord: vec2(0.0, 0.0),
    },
    Vertex {
        pos: vec3(0.5, 0.5, -0.5),
        color: vec3(0.0, 0.0, 1.0),
        tex_coord: vec2(0.0, 1.0),
    },
    Vertex {
        pos: vec3(-0.5, 0.5, -0.5),
        color: vec3(1.0, 0.0, 0.0),
        tex_coord: vec2(1.0, 1.0),
    },
];

pub const INDICES: [u32; 12] = [
    // First square
    0, 1, 2, 2, 3, 0, // Second square
    4, 5, 6, 6, 7, 4,
];

pub struct Vertex {
    pos: Vector3<f32>,
    color: Vector3<f32>,
    tex_coord: Vector2<f32>,
}

impl Vertex {
    pub fn get_binding_description() -> vk::VertexInputBindingDescription {
        vk::VertexInputBindingDescription {
            binding: 0,
            stride: std::mem::size_of::<Vertex>() as u32,
            input_rate: vk::VertexInputRate::VERTEX,
        }
    }

    pub fn get_attribute_descriptions() -> [vk::VertexInputAttributeDescription; 3] {
        [
            vk::VertexInputAttributeDescription {
                binding: 0,
                location: 0,
                format: vk::Format::R32G32B32_SFLOAT,
                offset: offset_of!(Vertex, pos) as u32,
            },
            vk::VertexInputAttributeDescription {
                binding: 0,
                location: 1,
                format: vk::Format::R32G32B32_SFLOAT,
                offset: offset_of!(Vertex, color) as u32,
            },
            vk::VertexInputAttributeDescription {
                binding: 0,
                location: 2,
                format: vk::Format::R32G32_SFLOAT,
                offset: offset_of!(Vertex, tex_coord) as u32,
            },
        ]
    }
}
