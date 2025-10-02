mod vulkan;
use vulkan::vulkan::Vulkan;

fn main() {
    let mut vulkan = Vulkan::new();
    vulkan.run();
}
