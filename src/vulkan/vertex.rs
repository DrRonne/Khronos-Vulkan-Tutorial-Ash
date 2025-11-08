use ash::vk;
use glm::{Vector2, Vector3};
use memoffset::offset_of;
use std::hash::{Hash, Hasher};

#[derive(Copy, Clone)]
pub struct Vertex {
    pub pos: Vector3<f32>,
    pub color: Vector3<f32>,
    pub tex_coord: Vector2<f32>,
}

impl PartialEq for Vertex {
    fn eq(&self, other: &Self) -> bool {
        for i in 0..3 {
            if self.pos[i].to_bits() != other.pos[i].to_bits() {
                return false;
            }
            if self.color[i].to_bits() != other.color[i].to_bits() {
                return false;
            }
        }
        for i in 0..2 {
            if self.tex_coord[i].to_bits() != other.tex_coord[i].to_bits() {
                return false;
            }
        }
        true
    }
}
impl Eq for Vertex {}

impl Hash for Vertex {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for i in 0..3 {
            state.write_u32(self.pos[i].to_bits());
            state.write_u32(self.color[i].to_bits());
        }
        for i in 0..2 {
            state.write_u32(self.tex_coord[i].to_bits());
        }
    }
}

#[allow(dead_code)]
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
