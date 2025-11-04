use ash::{Device, Entry, Instance, khr::surface, vk, vk::Handle};
use glfw::{Glfw, PWindow, WindowHint, fail_on_errors};
use glm;
use num_traits::identities::One;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

use crate::vulkan::uniform_buffer_object::UniformBufferObject;
use crate::vulkan::vertex::Vertex;

const WIDTH: u32 = 800;
const HEIGHT: u32 = 600;
const MODEL_PATH: &str = "src/vulkan/meshes/viking_room.obj";
const TEXTURE_PATH: &str = "src/vulkan/textures/viking_room.png";

const ENABLE_VALIDATION_LAYERS: bool = true;
const VALIDATION_LAYERS: [&str; 1] = ["VK_LAYER_KHRONOS_validation"];

const DEVICE_EXTENSIONS: [&std::ffi::CStr; 5] = [
    vk::KHR_SWAPCHAIN_NAME,
    vk::KHR_SPIRV_1_4_NAME,
    vk::KHR_SYNCHRONIZATION2_NAME,
    vk::KHR_CREATE_RENDERPASS2_NAME,
    vk::KHR_SHADER_DRAW_PARAMETERS_NAME,
];

const MAX_FRAMES_IN_FLIGHT: usize = 2;

pub struct Vulkan {
    glfw: Option<Glfw>,
    window: Option<PWindow>,
    entry: Option<Entry>,

    instance: Option<Instance>,
    physical_device: Option<vk::PhysicalDevice>,
    device: Option<Device>,
    graphics_queue: Option<vk::Queue>,
    surface: Option<vk::SurfaceKHR>,
    surface_loader: Option<surface::Instance>,
    presentation_queue: Option<vk::Queue>,
    swap_chain_loader: Option<ash::khr::swapchain::Device>,
    swap_chain: Option<vk::SwapchainKHR>,
    swap_chain_images: Option<Vec<vk::Image>>,
    swap_chain_image_format: Option<vk::Format>,
    swap_chain_extent: Option<vk::Extent2D>,
    swap_chain_image_views: Option<Vec<vk::ImageView>>,
    descriptor_set_layout: Option<vk::DescriptorSetLayout>,
    pipeline_layout: Option<vk::PipelineLayout>,
    graphics_pipeline: Option<vk::Pipeline>,
    command_pool: Option<vk::CommandPool>,
    command_buffers: Option<Vec<vk::CommandBuffer>>,
    present_complete_semaphores: Option<Vec<vk::Semaphore>>,
    render_finished_semaphores: Option<Vec<vk::Semaphore>>,
    in_flight_fences: Option<Vec<vk::Fence>>,
    current_frame: usize,
    semaphore_index: usize,
    framebuffer_resized: Arc<AtomicBool>,
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    vertex_buffer: Option<vk::Buffer>,
    vertex_buffer_memory: Option<vk::DeviceMemory>,
    index_buffer: Option<vk::Buffer>,
    index_buffer_memory: Option<vk::DeviceMemory>,
    uniform_buffers: Option<Vec<vk::Buffer>>,
    uniform_buffers_memory: Option<Vec<vk::DeviceMemory>>,
    instant: Instant,
    descriptor_pool: Option<vk::DescriptorPool>,
    descriptor_sets: Option<Vec<vk::DescriptorSet>>,
    mip_levels: u32,
    texture_image: Option<vk::Image>,
    texture_image_memory: Option<vk::DeviceMemory>,
    texture_image_view: Option<vk::ImageView>,
    texture_sampler: Option<vk::Sampler>,
    depth_image: Option<vk::Image>,
    depth_image_memory: Option<vk::DeviceMemory>,
    depth_image_view: Option<vk::ImageView>,
    msaa_samples: vk::SampleCountFlags,
    color_image: Option<vk::Image>,
    color_image_memory: Option<vk::DeviceMemory>,
    color_image_view: Option<vk::ImageView>,
}

impl Vulkan {
    pub fn new() -> Self {
        Vulkan {
            glfw: None,
            window: None,
            entry: None,
            instance: None,
            physical_device: None,
            device: None,
            graphics_queue: None,
            surface: None,
            surface_loader: None,
            presentation_queue: None,
            swap_chain_loader: None,
            swap_chain: None,
            swap_chain_images: None,
            swap_chain_image_format: None,
            swap_chain_extent: None,
            swap_chain_image_views: None,
            descriptor_set_layout: None,
            pipeline_layout: None,
            graphics_pipeline: None,
            command_pool: None,
            command_buffers: None,
            present_complete_semaphores: None,
            render_finished_semaphores: None,
            in_flight_fences: None,
            current_frame: 0,
            semaphore_index: 0,
            framebuffer_resized: Arc::new(AtomicBool::new(false)),
            vertices: Vec::<Vertex>::new(),
            indices: Vec::<u32>::new(),
            vertex_buffer: None,
            vertex_buffer_memory: None,
            index_buffer: None,
            index_buffer_memory: None,
            uniform_buffers: None,
            uniform_buffers_memory: None,
            instant: Instant::now(),
            descriptor_pool: None,
            descriptor_sets: None,
            mip_levels: 0,
            texture_image: None,
            texture_image_memory: None,
            texture_image_view: None,
            texture_sampler: None,
            depth_image: None,
            depth_image_memory: None,
            depth_image_view: None,
            msaa_samples: vk::SampleCountFlags::TYPE_1,
            color_image: None,
            color_image_memory: None,
            color_image_view: None,
        }
    }

    pub fn run(&mut self) {
        self.init_window();
        self.init_vulkan();
        self.main_loop();
    }

    fn init_window(&mut self) {
        let mut glfw = glfw::init(fail_on_errors!()).expect("Failed to initialize GLFW");

        glfw.window_hint(WindowHint::ClientApi(glfw::ClientApiHint::NoApi));
        glfw.window_hint(WindowHint::Resizable(true));

        let (mut window, _events) = glfw
            .create_window(WIDTH, HEIGHT, "Vulkan", glfw::WindowMode::Windowed)
            .expect("Failed to create GLFW window");

        // Clone the Arc so the callback has its own reference
        let resize_flag = Arc::clone(&self.framebuffer_resized);

        window.set_framebuffer_size_callback(
            move |_window: &mut glfw::Window, _w: i32, _h: i32| {
                resize_flag.store(true, Ordering::SeqCst);
            },
        );

        window.set_key_polling(true);

        self.glfw = Some(glfw);
        self.window = Some(window);
    }

    fn init_vulkan(&mut self) {
        self.create_instance();
        self.create_surface();
        self.pick_physical_device();
        self.create_logical_device();
        self.create_swap_chain();
        self.create_image_views();
        self.create_descriptor_set_layout();
        self.create_graphics_pipeline();
        self.create_command_pool();
        self.create_color_resources();
        self.create_depth_resources();
        self.create_texture_image();
        self.create_texture_image_view();
        self.create_texture_sampler();
        self.load_model();
        self.create_vertex_buffer();
        self.create_index_buffer();
        self.create_uniform_buffers();
        self.create_descriptor_pool();
        self.create_descriptor_sets();
        self.create_command_buffers();
        self.create_sync_objects();
    }

    fn create_instance(&mut self) {
        self.entry = Some(Entry::linked());
        let app_name = std::ffi::CString::new("Hello Triangle").unwrap();
        let engine_name = std::ffi::CString::new("No engine").unwrap();
        let app_info = vk::ApplicationInfo {
            s_type: vk::StructureType::APPLICATION_INFO,
            p_next: std::ptr::null(),
            p_application_name: app_name.as_ptr(),
            application_version: vk::make_api_version(1, 0, 0, 0),
            p_engine_name: engine_name.as_ptr(),
            engine_version: vk::make_api_version(1, 0, 0, 0),
            api_version: vk::make_api_version(1, 4, 0, 0),
            _marker: std::marker::PhantomData,
        };

        // Get the required layers
        let layer_cstrings: Vec<std::ffi::CString>;
        let mut required_layers: Vec<*const i8> = Vec::new();
        if ENABLE_VALIDATION_LAYERS {
            layer_cstrings = VALIDATION_LAYERS
                .iter()
                .map(|layer| std::ffi::CString::new(*layer).unwrap())
                .collect();
            required_layers = layer_cstrings.iter().map(|layer| layer.as_ptr()).collect();
        }
        // Check if the required layers are supported by the Vulkan implementation.
        let layer_properties = unsafe {
            self.entry
                .as_ref()
                .unwrap()
                .enumerate_instance_layer_properties()
        }
        .expect("Failed to enumerate instance layer properties");
        for required_layer in VALIDATION_LAYERS.iter() {
            let found = layer_properties.iter().any(|layer_property| {
                let layer_name =
                    unsafe { std::ffi::CStr::from_ptr(layer_property.layer_name.as_ptr()) };
                layer_name
                    .to_str()
                    .map(|s| s == *required_layer)
                    .unwrap_or(false)
            });
            if !found {
                panic!("One or more required layers are not supported!");
            }
        }

        // Get required instance extensions from GLFW
        let glfw_extensions = self
            .glfw
            .as_ref()
            .unwrap()
            .get_required_instance_extensions()
            .expect("Failed to get required GLFW extensions");

        let extension_properties = unsafe {
            self.entry
                .as_ref()
                .unwrap()
                .enumerate_instance_extension_properties(None)
                .expect("Failed to enumerate instance extension properties")
        }; // Used instead of vk::raii::Context in C++ example
        for ext in &glfw_extensions {
            if !extension_properties.iter().any(|extension_property| {
                let ext_name =
                    unsafe { std::ffi::CStr::from_ptr(extension_property.extension_name.as_ptr()) };
                ext_name.to_str().map(|s| s == ext).unwrap_or(false)
            }) {
                panic!(
                    "Extension {} not found in Vulkan extension properties!",
                    ext
                );
            }
        }

        let extension_cstrings: Vec<std::ffi::CString> = glfw_extensions
            .iter()
            .map(|ext| std::ffi::CString::new(ext.as_str()).unwrap())
            .collect();
        let extension_ptrs: Vec<*const i8> =
            extension_cstrings.iter().map(|ext| ext.as_ptr()).collect();

        let create_info = vk::InstanceCreateInfo {
            p_application_info: &app_info,
            enabled_extension_count: glfw_extensions.len() as u32,
            pp_enabled_extension_names: extension_ptrs.as_ptr(),
            enabled_layer_count: required_layers.len() as u32,
            pp_enabled_layer_names: required_layers.as_ptr(),
            ..Default::default()
        };
        self.instance = Some(unsafe {
            self.entry
                .as_ref()
                .unwrap()
                .create_instance(&create_info, None)
                .expect("Failed to create Vulkan instance")
        });
    }

    fn pick_physical_device(&mut self) {
        let devices = unsafe { self.instance.as_ref().unwrap().enumerate_physical_devices() }
            .expect("Failed to enumerate physical devices!");
        if devices.is_empty() {
            panic!("No Vulkan-compatible physical devices found!");
        }
        let mut max_score = 0;
        'outer: for device in devices {
            let device_properties = unsafe {
                self.instance
                    .as_ref()
                    .unwrap()
                    .get_physical_device_properties(device)
            };
            let device_features = unsafe {
                self.instance
                    .as_ref()
                    .unwrap()
                    .get_physical_device_features(device)
            };
            let queue_families = unsafe {
                self.instance
                    .as_ref()
                    .unwrap()
                    .get_physical_device_queue_family_properties(device)
            };
            let mut score = 0;

            // Discrete GPUs have a significant performance advantage
            if device_properties.device_type == vk::PhysicalDeviceType::DISCRETE_GPU {
                score += 1000;
            }
            // Maximum possible size of textures affects graphics quality
            score += device_properties.limits.max_image_dimension2_d;
            // Application can't function without geometry shaders
            // We need version 1.3
            if device_features.geometry_shader == vk::FALSE
                || device_properties.api_version < vk::make_api_version(0, 1, 3, 0)
            {
                continue;
            }

            if device_features.sampler_anisotropy == vk::FALSE {
                continue;
            }

            let has_graphics_queue = queue_families
                .iter()
                .any(|qf| qf.queue_flags.contains(vk::QueueFlags::GRAPHICS));
            if !has_graphics_queue {
                continue;
            }
            let available_extensions = unsafe {
                self.instance
                    .as_ref()
                    .unwrap()
                    .enumerate_device_extension_properties(device)
            }
            .expect("Failed to get device extension properties");
            for extension in DEVICE_EXTENSIONS.iter() {
                let mut extension_found = false;
                for available_extension in available_extensions.iter() {
                    let ext_name = unsafe {
                        std::ffi::CStr::from_ptr(available_extension.extension_name.as_ptr())
                    };
                    if ext_name == *extension {
                        extension_found = true;
                        break;
                    }
                }
                if !extension_found {
                    continue 'outer;
                }
            }

            if score >= max_score {
                max_score = score;
                self.physical_device = Some(device);
                self.msaa_samples = self.get_max_usable_sample_count();
            }
        }

        if self.physical_device.is_none() {
            panic!("Failed to find a suitable GPU!");
        }
    }

    fn create_logical_device(&mut self) {
        let queue_family_properties = unsafe {
            self.instance
                .as_ref()
                .unwrap()
                .get_physical_device_queue_family_properties(self.physical_device.unwrap())
        };
        // Find graphics queue family index
        let graphics_queue_family_index = queue_family_properties
            .iter()
            .enumerate()
            .find(|(_index, info)| info.queue_flags.contains(vk::QueueFlags::GRAPHICS))
            .map(|(index, _info)| index)
            .expect("Failed to find a graphics queue family!")
            as u32;

        // Determine a queue family index that supports present
        let surface = self.surface.unwrap();
        let physical_device = self.physical_device.unwrap();

        // First, check if the graphics queue family supports present
        let supports_present = unsafe {
            self.surface_loader
                .as_ref()
                .unwrap()
                .get_physical_device_surface_support(
                    physical_device,
                    graphics_queue_family_index,
                    surface,
                )
                .expect("Failed to query surface support")
        };

        let mut presentation_queue_family_index = if supports_present {
            graphics_queue_family_index
        } else {
            queue_family_properties.len() as u32
        };

        // If not, look for a family that supports both graphics and present
        if presentation_queue_family_index == queue_family_properties.len() as u32 {
            for (i, info) in queue_family_properties.iter().enumerate() {
                let supports_graphics = info.queue_flags.contains(vk::QueueFlags::GRAPHICS);
                let supports_present = unsafe {
                    self.surface_loader
                        .as_ref()
                        .unwrap()
                        .get_physical_device_surface_support(physical_device, i as u32, surface)
                        .expect("Failed to query surface support")
                };
                if supports_graphics && supports_present {
                    presentation_queue_family_index = i as u32;
                    break;
                }
            }
        }

        // If still not found, look for any family that supports present
        if presentation_queue_family_index == queue_family_properties.len() as u32 {
            for (i, _info) in queue_family_properties.iter().enumerate() {
                let supports_present = unsafe {
                    self.surface_loader
                        .as_ref()
                        .unwrap()
                        .get_physical_device_surface_support(physical_device, i as u32, surface)
                        .expect("Failed to query surface support")
                };
                if supports_present {
                    presentation_queue_family_index = i as u32;
                    break;
                }
            }
        }

        // If either index is invalid, terminate
        if graphics_queue_family_index == queue_family_properties.len() as u32
            || presentation_queue_family_index == queue_family_properties.len() as u32
        {
            panic!("Could not find a queue for graphics or present -> terminating");
        }
        const QUEUE_PRIORITY: f32 = 1.0;
        let device_queue_create_info = vk::DeviceQueueCreateInfo {
            queue_family_index: graphics_queue_family_index,
            queue_count: 1,
            p_queue_priorities: (&QUEUE_PRIORITY as *const f32),
            ..Default::default()
        };

        // Create feature chain
        let mut dynamic_rendering_features = vk::PhysicalDeviceDynamicRenderingFeatures {
            s_type: vk::StructureType::PHYSICAL_DEVICE_DYNAMIC_RENDERING_FEATURES,
            p_next: std::ptr::null_mut(),
            dynamic_rendering: vk::TRUE,
            ..Default::default()
        };

        let mut sync2_features = vk::PhysicalDeviceSynchronization2Features {
            s_type: vk::StructureType::PHYSICAL_DEVICE_SYNCHRONIZATION_2_FEATURES,
            p_next: &mut dynamic_rendering_features as *mut _ as *mut std::ffi::c_void,
            synchronization2: vk::TRUE,
            ..Default::default()
        };

        // 2. Define the base feature struct chain (PhysicalDeviceFeatures2)
        let mut features2 = vk::PhysicalDeviceFeatures2 {
            s_type: vk::StructureType::PHYSICAL_DEVICE_FEATURES_2,
            p_next: &mut sync2_features as *mut _ as *mut std::ffi::c_void,
            features: vk::PhysicalDeviceFeatures {
                sampler_anisotropy: vk::TRUE,
                ..Default::default()
            },
            ..Default::default()
        };

        let device_extension_ptrs: Vec<*const i8> =
            DEVICE_EXTENSIONS.iter().map(|ext| ext.as_ptr()).collect();

        // 3. Build device create info, chaining the feature chain into p_next
        let device_create_info = vk::DeviceCreateInfo {
            s_type: vk::StructureType::DEVICE_CREATE_INFO,
            p_next: &mut features2 as *mut _ as *const std::ffi::c_void,
            queue_create_info_count: 1,
            p_queue_create_infos: &device_queue_create_info,
            enabled_extension_count: DEVICE_EXTENSIONS.len() as u32,
            pp_enabled_extension_names: device_extension_ptrs.as_ptr(),
            ..Default::default()
        };
        self.device = Some(unsafe {
            self.instance
                .as_ref()
                .unwrap()
                .create_device(self.physical_device.unwrap(), &device_create_info, None)
                .expect("Failed to create logical device!")
        });

        self.graphics_queue = Some(unsafe {
            self.device
                .as_ref()
                .unwrap()
                .get_device_queue(graphics_queue_family_index, 0)
        });
        self.presentation_queue = Some(unsafe {
            self.device
                .as_ref()
                .unwrap()
                .get_device_queue(presentation_queue_family_index, 0)
        });
    }

    fn create_surface(&mut self) {
        self.surface_loader = Some(surface::Instance::new(
            self.entry.as_ref().unwrap(),
            self.instance.as_ref().unwrap(),
        ));
        let instance = self.instance.as_ref().unwrap().handle();
        let window = self.window.as_ref().unwrap();

        let mut surface = vk::SurfaceKHR::null();
        let result = unsafe {
            window.create_window_surface(
                instance.as_raw() as *mut _,
                std::ptr::null(),
                &mut surface as *mut vk::SurfaceKHR as *mut _,
            )
        };
        if result != vk::Result::SUCCESS.as_raw() {
            panic!("Failed to create window surface: {:?}", result);
        }
        self.surface = Some(surface);
    }

    fn choose_swap_surface_format(
        &self,
        available_formats: Vec<vk::SurfaceFormatKHR>,
    ) -> vk::SurfaceFormatKHR {
        for available_format in &available_formats {
            if available_format.format == vk::Format::B8G8R8A8_SRGB
                && available_format.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR
            {
                return *available_format;
            }
        }
        available_formats[0]
    }

    fn choose_swap_extent(&self, capabilities: vk::SurfaceCapabilitiesKHR) -> vk::Extent2D {
        if capabilities.current_extent.width != u32::MAX {
            capabilities.current_extent
        } else {
            let width = WIDTH.clamp(
                capabilities.min_image_extent.width,
                capabilities.max_image_extent.width,
            );
            let height = HEIGHT.clamp(
                capabilities.min_image_extent.height,
                capabilities.max_image_extent.height,
            );
            vk::Extent2D { width, height }
        }
    }

    fn choose_swap_present_mode(&self) -> vk::PresentModeKHR {
        let available_present_modes = unsafe {
            self.surface_loader
                .as_ref()
                .unwrap()
                .get_physical_device_surface_present_modes(
                    self.physical_device.unwrap(),
                    self.surface.unwrap(),
                )
                .expect("Failed to get present modes")
        };
        for &available_present_mode in &available_present_modes {
            if available_present_mode == vk::PresentModeKHR::MAILBOX {
                return available_present_mode;
            }
        }
        vk::PresentModeKHR::FIFO
    }

    fn create_swap_chain(&mut self) {
        let surface_capabilities = unsafe {
            self.surface_loader
                .as_ref()
                .unwrap()
                .get_physical_device_surface_capabilities(
                    self.physical_device.unwrap(),
                    self.surface.unwrap(),
                )
                .expect("Failed to get surface capabilities")
        };
        let formats = unsafe {
            self.surface_loader
                .as_ref()
                .unwrap()
                .get_physical_device_surface_formats(
                    self.physical_device.unwrap(),
                    self.surface.unwrap(),
                )
                .expect("Failed to get surface formats")
        };
        let swap_chain_surface_format = self.choose_swap_surface_format(formats);
        let swap_chain_extent = self.choose_swap_extent(surface_capabilities);
        let mut min_image_count = std::cmp::max(3, surface_capabilities.min_image_count);
        min_image_count = if surface_capabilities.max_image_count > 0
            && min_image_count > surface_capabilities.max_image_count
        {
            surface_capabilities.max_image_count
        } else {
            min_image_count
        };

        let swap_chain_create_info = vk::SwapchainCreateInfoKHR {
            flags: vk::SwapchainCreateFlagsKHR::empty(),
            surface: self.surface.unwrap(),
            min_image_count: min_image_count,
            image_format: swap_chain_surface_format.format,
            image_color_space: swap_chain_surface_format.color_space,
            image_extent: swap_chain_extent,
            image_array_layers: 1,
            image_usage: vk::ImageUsageFlags::COLOR_ATTACHMENT,
            image_sharing_mode: vk::SharingMode::EXCLUSIVE,
            pre_transform: surface_capabilities.current_transform,
            composite_alpha: vk::CompositeAlphaFlagsKHR::OPAQUE,
            present_mode: self.choose_swap_present_mode(),
            clipped: vk::TRUE,
            old_swapchain: vk::SwapchainKHR::null(),
            ..Default::default()
        };
        self.swap_chain_loader = Some(ash::khr::swapchain::Device::new(
            self.instance.as_ref().unwrap(),
            self.device.as_ref().unwrap(),
        ));
        self.swap_chain = Some(unsafe {
            self.swap_chain_loader
                .as_ref()
                .unwrap()
                .create_swapchain(&swap_chain_create_info, None)
                .expect("Failed to create swap chain")
        });
        self.swap_chain_images = Some(unsafe {
            self.swap_chain_loader
                .as_ref()
                .unwrap()
                .get_swapchain_images(self.swap_chain.unwrap())
                .expect("Failed to get swap chain images")
        });
        self.swap_chain_image_format = Some(swap_chain_surface_format.format);
        self.swap_chain_extent = Some(swap_chain_extent);
    }

    fn create_image_view(
        &self,
        image: vk::Image,
        format: vk::Format,
        mip_levels: u32,
        aspect_flags: vk::ImageAspectFlags,
    ) -> vk::ImageView {
        let view_info = vk::ImageViewCreateInfo {
            image: image,
            view_type: vk::ImageViewType::TYPE_2D,
            format: format,
            subresource_range: vk::ImageSubresourceRange {
                aspect_mask: aspect_flags,
                base_mip_level: 0,
                level_count: mip_levels,
                base_array_layer: 0,
                layer_count: 1,
            },
            ..Default::default()
        };
        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .create_image_view(&view_info, None)
                .expect("Failed to create image view")
        }
    }

    fn create_image_views(&mut self) {
        self.swap_chain_image_views = Some(Vec::new());
        for &image in self.swap_chain_images.as_ref().unwrap() {
            let image_view = self.create_image_view(
                image,
                self.swap_chain_image_format.unwrap(),
                1,
                vk::ImageAspectFlags::COLOR,
            );
            self.swap_chain_image_views
                .as_mut()
                .unwrap()
                .push(image_view);
        }
    }

    fn read_file(&self, path: &std::path::Path) -> Vec<u8> {
        std::fs::read(path).expect("Failed to read file")
    }

    fn create_shader_module(&self, code: Vec<u8>) -> vk::ShaderModule {
        let create_info = vk::ShaderModuleCreateInfo {
            code_size: code.len(),
            p_code: code.as_ptr() as *const u32,
            ..Default::default()
        };
        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .create_shader_module(&create_info, None)
                .expect("Failed to create shader module")
        }
    }

    fn create_graphics_pipeline(&mut self) {
        let shader_module = self.create_shader_module(
            self.read_file(std::path::Path::new("src/vulkan/shaders/shader.spv")),
        );
        let vert_p_name = std::ffi::CString::new("vertMain").unwrap();
        let vert_shader_stage_info = vk::PipelineShaderStageCreateInfo {
            s_type: vk::StructureType::PIPELINE_SHADER_STAGE_CREATE_INFO,
            stage: vk::ShaderStageFlags::VERTEX,
            module: shader_module,
            p_name: vert_p_name.as_ptr(),
            ..Default::default()
        };
        let frag_p_name = std::ffi::CString::new("fragMain").unwrap();
        let frag_shader_stage_info = vk::PipelineShaderStageCreateInfo {
            s_type: vk::StructureType::PIPELINE_SHADER_STAGE_CREATE_INFO,
            stage: vk::ShaderStageFlags::FRAGMENT,
            module: shader_module,
            p_name: frag_p_name.as_ptr(),
            ..Default::default()
        };
        let shader_stages = [vert_shader_stage_info, frag_shader_stage_info];

        let dynamic_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
        let dynamic_state_info = vk::PipelineDynamicStateCreateInfo {
            s_type: vk::StructureType::PIPELINE_DYNAMIC_STATE_CREATE_INFO,
            dynamic_state_count: dynamic_states.len() as u32,
            p_dynamic_states: dynamic_states.as_ptr(),
            ..Default::default()
        };
        let binding_description = Vertex::get_binding_description();
        let attribute_descriptions = Vertex::get_attribute_descriptions();
        let vertex_input_info = vk::PipelineVertexInputStateCreateInfo {
            s_type: vk::StructureType::PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO,
            vertex_binding_description_count: 1,
            p_vertex_binding_descriptions: &binding_description,
            vertex_attribute_description_count: attribute_descriptions.len() as u32,
            p_vertex_attribute_descriptions: attribute_descriptions.as_ptr(),
            ..Default::default()
        };
        let input_assembly = vk::PipelineInputAssemblyStateCreateInfo {
            s_type: vk::StructureType::PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO,
            topology: vk::PrimitiveTopology::TRIANGLE_LIST,
            primitive_restart_enable: vk::FALSE,
            ..Default::default()
        };
        let viewport_state = vk::PipelineViewportStateCreateInfo {
            s_type: vk::StructureType::PIPELINE_VIEWPORT_STATE_CREATE_INFO,
            viewport_count: 1,
            scissor_count: 1,
            ..Default::default()
        };
        let rasterizer = vk::PipelineRasterizationStateCreateInfo {
            s_type: vk::StructureType::PIPELINE_RASTERIZATION_STATE_CREATE_INFO,
            depth_clamp_enable: vk::FALSE,
            rasterizer_discard_enable: vk::FALSE,
            polygon_mode: vk::PolygonMode::FILL,
            line_width: 1.0,
            cull_mode: vk::CullModeFlags::BACK,
            front_face: vk::FrontFace::COUNTER_CLOCKWISE,
            depth_bias_enable: vk::FALSE,
            ..Default::default()
        };
        let multisampling = vk::PipelineMultisampleStateCreateInfo {
            s_type: vk::StructureType::PIPELINE_MULTISAMPLE_STATE_CREATE_INFO,
            sample_shading_enable: vk::FALSE,
            rasterization_samples: self.msaa_samples,
            ..Default::default()
        };
        let depth_stencil = vk::PipelineDepthStencilStateCreateInfo {
            s_type: vk::StructureType::PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO,
            depth_test_enable: vk::TRUE,
            depth_write_enable: vk::TRUE,
            depth_compare_op: vk::CompareOp::LESS,
            depth_bounds_test_enable: vk::FALSE,
            stencil_test_enable: vk::FALSE,
            ..Default::default()
        };
        let color_blend_attachment = vk::PipelineColorBlendAttachmentState {
            color_write_mask: vk::ColorComponentFlags::R
                | vk::ColorComponentFlags::G
                | vk::ColorComponentFlags::B
                | vk::ColorComponentFlags::A,
            blend_enable: vk::FALSE,
            ..Default::default()
        };
        let color_blending = vk::PipelineColorBlendStateCreateInfo {
            s_type: vk::StructureType::PIPELINE_COLOR_BLEND_STATE_CREATE_INFO,
            logic_op_enable: vk::FALSE,
            attachment_count: 1,
            p_attachments: &color_blend_attachment,
            ..Default::default()
        };

        let pipeline_layout_info = vk::PipelineLayoutCreateInfo {
            s_type: vk::StructureType::PIPELINE_LAYOUT_CREATE_INFO,
            set_layout_count: 1,
            p_set_layouts: &self.descriptor_set_layout.unwrap(),
            push_constant_range_count: 0,
            ..Default::default()
        };
        self.pipeline_layout = Some(unsafe {
            self.device
                .as_ref()
                .unwrap()
                .create_pipeline_layout(&pipeline_layout_info, None)
                .expect("Failed to create pipeline layout")
        });

        let depth_format = self.find_depth_format();

        let pipeline_rendering_create_info = vk::PipelineRenderingCreateInfo {
            s_type: vk::StructureType::PIPELINE_RENDERING_CREATE_INFO,
            color_attachment_count: 1,
            p_color_attachment_formats: &self.swap_chain_image_format.unwrap(),
            depth_attachment_format: depth_format,
            ..Default::default()
        };
        let pipeline_create_info = vk::GraphicsPipelineCreateInfo {
            s_type: vk::StructureType::GRAPHICS_PIPELINE_CREATE_INFO,
            p_next: &pipeline_rendering_create_info as *const _ as *const std::ffi::c_void,
            stage_count: shader_stages.len() as u32,
            p_stages: shader_stages.as_ptr(),
            p_vertex_input_state: &vertex_input_info,
            p_input_assembly_state: &input_assembly,
            p_viewport_state: &viewport_state,
            p_rasterization_state: &rasterizer,
            p_multisample_state: &multisampling,
            p_depth_stencil_state: &depth_stencil,
            p_color_blend_state: &color_blending,
            p_dynamic_state: &dynamic_state_info,
            layout: self.pipeline_layout.unwrap(),
            render_pass: vk::RenderPass::null(),
            subpass: 0,
            base_pipeline_handle: vk::Pipeline::null(),
            base_pipeline_index: -1,
            ..Default::default()
        };
        self.graphics_pipeline = Some(unsafe {
            self.device
                .as_ref()
                .unwrap()
                .create_graphics_pipelines(vk::PipelineCache::null(), &[pipeline_create_info], None)
                .expect("Failed to create graphics pipeline")[0]
        });

        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .destroy_shader_module(shader_module, None);
        }
    }

    fn create_command_pool(&mut self) {
        let queue_family_properties = unsafe {
            self.instance
                .as_ref()
                .unwrap()
                .get_physical_device_queue_family_properties(self.physical_device.unwrap())
        };
        let graphics_queue_family_index = queue_family_properties
            .iter()
            .enumerate()
            .find(|(_index, info)| info.queue_flags.contains(vk::QueueFlags::GRAPHICS))
            .map(|(index, _info)| index)
            .expect("Failed to find a graphics queue family!")
            as u32;

        let pool_create_info = vk::CommandPoolCreateInfo {
            s_type: vk::StructureType::COMMAND_POOL_CREATE_INFO,
            flags: vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER,
            queue_family_index: graphics_queue_family_index,
            ..Default::default()
        };
        self.command_pool = Some(unsafe {
            self.device
                .as_ref()
                .unwrap()
                .create_command_pool(&pool_create_info, None)
                .expect("Failed to create command pool")
        });
    }

    fn create_command_buffers(&mut self) {
        let alloc_info = vk::CommandBufferAllocateInfo {
            s_type: vk::StructureType::COMMAND_BUFFER_ALLOCATE_INFO,
            command_pool: self.command_pool.unwrap(),
            level: vk::CommandBufferLevel::PRIMARY,
            command_buffer_count: MAX_FRAMES_IN_FLIGHT as u32,
            ..Default::default()
        };
        let command_buffers = unsafe {
            self.device
                .as_ref()
                .unwrap()
                .allocate_command_buffers(&alloc_info)
                .expect("Failed to allocate command buffers")
        };
        self.command_buffers = Some(command_buffers);
    }

    fn transition_image_layout(
        &self,
        current_frame: u32,
        command_buffer: vk::CommandBuffer,
        old_layout: vk::ImageLayout,
        new_layout: vk::ImageLayout,
        src_access_mask: vk::AccessFlags2,
        dst_access_mask: vk::AccessFlags2,
        src_stage_mask: vk::PipelineStageFlags2,
        dst_stage_mask: vk::PipelineStageFlags2,
    ) {
        let barrier = vk::ImageMemoryBarrier2 {
            old_layout,
            new_layout,
            src_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
            dst_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
            image: self.swap_chain_images.as_ref().unwrap()[current_frame as usize],
            subresource_range: vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                base_mip_level: 0,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            },
            src_access_mask,
            dst_access_mask,
            src_stage_mask,
            dst_stage_mask,
            ..Default::default()
        };
        let barriers = [barrier];
        let dependency_info = vk::DependencyInfo {
            s_type: vk::StructureType::DEPENDENCY_INFO,
            dependency_flags: vk::DependencyFlags::empty(),
            image_memory_barrier_count: 1,
            p_image_memory_barriers: barriers.as_ptr(),
            ..Default::default()
        };
        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .cmd_pipeline_barrier2(command_buffer, &dependency_info);
        }
    }

    fn record_command_buffer(&self, image_index: u32) {
        let begin_info = vk::CommandBufferBeginInfo {
            s_type: vk::StructureType::COMMAND_BUFFER_BEGIN_INFO,
            p_next: std::ptr::null(),
            flags: vk::CommandBufferUsageFlags::empty(), // or ONE_TIME_SUBMIT
            p_inheritance_info: std::ptr::null(),
            ..Default::default()
        };
        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .begin_command_buffer(
                    self.command_buffers.as_ref().unwrap()[self.current_frame],
                    &begin_info,
                )
                .expect("Failed to begin recording command buffer");
        }
        self.transition_image_layout(
            image_index,
            self.command_buffers.as_ref().unwrap()[self.current_frame],
            vk::ImageLayout::UNDEFINED,
            vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
            vk::AccessFlags2::empty(),
            vk::AccessFlags2::COLOR_ATTACHMENT_WRITE,
            vk::PipelineStageFlags2::TOP_OF_PIPE,
            vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT,
        );

        let depth_barrier = vk::ImageMemoryBarrier2 {
            old_layout: vk::ImageLayout::UNDEFINED,
            new_layout: vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL,
            src_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
            dst_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
            image: self.depth_image.unwrap(),
            subresource_range: vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::DEPTH,
                base_mip_level: 0,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            },
            src_access_mask: vk::AccessFlags2::empty(),
            dst_access_mask: vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_READ
                | vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_WRITE,
            src_stage_mask: vk::PipelineStageFlags2::TOP_OF_PIPE,
            dst_stage_mask: vk::PipelineStageFlags2::EARLY_FRAGMENT_TESTS,
            ..Default::default()
        };
        let depth_dependency_info = vk::DependencyInfo {
            s_type: vk::StructureType::DEPENDENCY_INFO,
            dependency_flags: vk::DependencyFlags::empty(),
            image_memory_barrier_count: 1,
            p_image_memory_barriers: &depth_barrier,
            ..Default::default()
        };
        unsafe {
            self.device.as_ref().unwrap().cmd_pipeline_barrier2(
                self.command_buffers.as_ref().unwrap()[self.current_frame],
                &depth_dependency_info,
            );
        }

        let clear_color = vk::ClearValue {
            color: vk::ClearColorValue {
                float32: [0.0, 0.0, 0.0, 1.0],
            },
        };
        let clear_depth = vk::ClearValue {
            depth_stencil: vk::ClearDepthStencilValue {
                depth: 1.0,
                stencil: 0,
            },
        };
        let color_attachment_info = vk::RenderingAttachmentInfo {
            s_type: vk::StructureType::RENDERING_ATTACHMENT_INFO,
            image_view: self.color_image_view.unwrap(),
            resolve_mode: vk::ResolveModeFlags::AVERAGE,
            resolve_image_view: self.swap_chain_image_views.as_ref().unwrap()[image_index as usize],
            resolve_image_layout: vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
            image_layout: vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
            load_op: vk::AttachmentLoadOp::CLEAR,
            store_op: vk::AttachmentStoreOp::STORE,
            clear_value: clear_color,
            ..Default::default()
        };
        let depth_attachment_info = vk::RenderingAttachmentInfo {
            image_view: self.depth_image_view.unwrap(),
            image_layout: vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL,
            load_op: vk::AttachmentLoadOp::CLEAR,
            store_op: vk::AttachmentStoreOp::DONT_CARE,
            clear_value: clear_depth,
            ..Default::default()
        };
        let rendering_info = vk::RenderingInfo {
            s_type: vk::StructureType::RENDERING_INFO,
            render_area: vk::Rect2D {
                offset: vk::Offset2D { x: 0, y: 0 },
                extent: self.swap_chain_extent.unwrap(),
            },
            layer_count: 1,
            color_attachment_count: 1,
            p_color_attachments: &color_attachment_info,
            p_depth_attachment: &depth_attachment_info,
            ..Default::default()
        };

        unsafe {
            self.device.as_ref().unwrap().cmd_begin_rendering(
                self.command_buffers.as_ref().unwrap()[self.current_frame],
                &rendering_info,
            );
            self.device.as_ref().unwrap().cmd_bind_pipeline(
                self.command_buffers.as_ref().unwrap()[self.current_frame],
                vk::PipelineBindPoint::GRAPHICS,
                self.graphics_pipeline.unwrap(),
            );
            self.device.as_ref().unwrap().cmd_set_viewport(
                self.command_buffers.as_ref().unwrap()[self.current_frame],
                0,
                &[vk::Viewport {
                    x: 0.0,
                    y: 0.0,
                    width: self.swap_chain_extent.unwrap().width as f32,
                    height: self.swap_chain_extent.unwrap().height as f32,
                    min_depth: 0.0,
                    max_depth: 1.0,
                }],
            );
            self.device.as_ref().unwrap().cmd_set_scissor(
                self.command_buffers.as_ref().unwrap()[self.current_frame],
                0,
                &[vk::Rect2D {
                    offset: vk::Offset2D { x: 0, y: 0 },
                    extent: self.swap_chain_extent.unwrap(),
                }],
            );
            self.device.as_ref().unwrap().cmd_bind_vertex_buffers(
                self.command_buffers.as_ref().unwrap()[self.current_frame],
                0,
                [self.vertex_buffer.unwrap()].as_ref(),
                &[0],
            );
            self.device.as_ref().unwrap().cmd_bind_index_buffer(
                self.command_buffers.as_ref().unwrap()[self.current_frame],
                self.index_buffer.unwrap(),
                0,
                vk::IndexType::UINT32,
            );
            self.device.as_ref().unwrap().cmd_bind_descriptor_sets(
                self.command_buffers.as_ref().unwrap()[self.current_frame],
                vk::PipelineBindPoint::GRAPHICS,
                self.pipeline_layout.unwrap(),
                0,
                &[self.descriptor_sets.as_ref().unwrap()[self.current_frame]],
                &[],
            );
            self.device.as_ref().unwrap().cmd_draw_indexed(
                self.command_buffers.as_ref().unwrap()[self.current_frame],
                self.indices.len() as u32,
                1,
                0,
                0,
                0,
            );
            self.device
                .as_ref()
                .unwrap()
                .cmd_end_rendering(self.command_buffers.as_ref().unwrap()[self.current_frame]);
        }
        self.transition_image_layout(
            image_index,
            self.command_buffers.as_ref().unwrap()[self.current_frame],
            vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
            vk::ImageLayout::PRESENT_SRC_KHR,
            vk::AccessFlags2::COLOR_ATTACHMENT_WRITE,
            vk::AccessFlags2::empty(),
            vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT,
            vk::PipelineStageFlags2::BOTTOM_OF_PIPE,
        );
        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .end_command_buffer(self.command_buffers.as_ref().unwrap()[self.current_frame])
                .expect("Failed to record command buffer");
        }
    }

    fn create_semaphore(&mut self) -> vk::Semaphore {
        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .create_semaphore(
                    &vk::SemaphoreCreateInfo {
                        s_type: vk::StructureType::SEMAPHORE_CREATE_INFO,
                        ..Default::default()
                    },
                    None,
                )
                .expect("Failed to create semaphore")
        }
    }

    fn create_sync_objects(&mut self) {
        self.present_complete_semaphores = Some(Vec::new());
        self.render_finished_semaphores = Some(Vec::new());
        for _ in 0..self.swap_chain_images.as_ref().unwrap().len() {
            let present_semaphore = self.create_semaphore();
            let render_semaphore = self.create_semaphore();
            self.present_complete_semaphores
                .as_mut()
                .unwrap()
                .push(present_semaphore);
            self.render_finished_semaphores
                .as_mut()
                .unwrap()
                .push(render_semaphore);
        }

        self.in_flight_fences = Some(
            std::iter::repeat_with(|| unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .create_fence(
                        &vk::FenceCreateInfo {
                            s_type: vk::StructureType::FENCE_CREATE_INFO,
                            flags: vk::FenceCreateFlags::SIGNALED,
                            ..Default::default()
                        },
                        None,
                    )
                    .expect("Failed to create fence")
            })
            .take(MAX_FRAMES_IN_FLIGHT)
            .collect::<Vec<_>>(),
        );
    }

    fn draw_frame(&mut self) {
        loop {
            match unsafe {
                self.device.as_ref().unwrap().wait_for_fences(
                    &[self.in_flight_fences.as_ref().unwrap()[self.current_frame]],
                    true,
                    std::u64::MAX,
                )
            } {
                Ok(()) => {
                    break;
                }
                Err(error) => {
                    panic!("Error from device.waitForFences: {:?}", error);
                }
            }
        }
        let image_index;
        unsafe {
            (image_index, _) = self
                .swap_chain_loader
                .as_ref()
                .unwrap()
                .acquire_next_image(
                    self.swap_chain.unwrap(),
                    std::u64::MAX,
                    self.present_complete_semaphores.as_ref().unwrap()[self.semaphore_index],
                    vk::Fence::null(),
                )
                .expect("Failed to acquire next image");
        }
        self.update_uniform_buffer(self.current_frame);

        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .reset_fences(&[self.in_flight_fences.as_ref().unwrap()[self.current_frame]])
                .expect("Failed to reset fence");
        }

        self.record_command_buffer(image_index);

        unsafe {
            let submit_info = vk::SubmitInfo {
                s_type: vk::StructureType::SUBMIT_INFO,
                p_next: std::ptr::null(),
                wait_semaphore_count: 1,
                p_wait_semaphores: [
                    self.present_complete_semaphores.as_ref().unwrap()[self.semaphore_index]
                ]
                .as_ptr(),
                p_wait_dst_stage_mask: [vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT].as_ptr(),
                command_buffer_count: 1,
                p_command_buffers: [self.command_buffers.as_ref().unwrap()[self.current_frame]]
                    .as_ptr(),
                signal_semaphore_count: 1,
                p_signal_semaphores: [
                    self.render_finished_semaphores.as_ref().unwrap()[image_index as usize]
                ]
                .as_ptr(),
                ..Default::default()
            };

            self.device
                .as_ref()
                .unwrap()
                .queue_submit(
                    self.graphics_queue.unwrap(),
                    &[submit_info],
                    self.in_flight_fences.as_ref().unwrap()[self.current_frame],
                )
                .expect("Failed to submit draw command buffer");

            let present_info = vk::PresentInfoKHR {
                s_type: vk::StructureType::PRESENT_INFO_KHR,
                p_next: std::ptr::null(),
                wait_semaphore_count: 1,
                p_wait_semaphores: [
                    self.render_finished_semaphores.as_ref().unwrap()[image_index as usize]
                ]
                .as_ptr(),
                swapchain_count: 1,
                p_swapchains: [self.swap_chain.unwrap()].as_ptr(),
                p_image_indices: [image_index].as_ptr(),
                p_results: std::ptr::null_mut(),
                ..Default::default()
            };

            let suboptimal = self
                .swap_chain_loader
                .as_ref()
                .unwrap()
                .queue_present(self.presentation_queue.unwrap(), &present_info)
                .expect("Failed to present swapchain image");
            if suboptimal
                || self
                    .framebuffer_resized
                    .swap(false, std::sync::atomic::Ordering::SeqCst)
            {
                self.recreate_swap_chain();
            }
        }

        self.current_frame = (self.current_frame + 1) % MAX_FRAMES_IN_FLIGHT;
        self.semaphore_index =
            (self.semaphore_index + 1) % self.present_complete_semaphores.as_ref().unwrap().len();
    }

    fn cleanup_swap_chain(&mut self) {
        if let Some(depth_image_view) = self.depth_image_view.take() {
            unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .destroy_image_view(depth_image_view, None);
            }
        }
        if let Some(depth_image_memory) = self.depth_image_memory.take() {
            unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .free_memory(depth_image_memory, None);
            }
        }
        if let Some(depth_image) = self.depth_image.take() {
            unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .destroy_image(depth_image, None);
            }
        }
        if let Some(color_image_view) = self.color_image_view.take() {
            unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .destroy_image_view(color_image_view, None);
            }
        }
        if let Some(color_image_memory) = self.color_image_memory.take() {
            unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .free_memory(color_image_memory, None);
            }
        }
        if let Some(color_image) = self.color_image.take() {
            unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .destroy_image(color_image, None);
            }
        }
        if let Some(image_views) = self.swap_chain_image_views.take() {
            for image_view in image_views {
                unsafe {
                    self.device
                        .as_ref()
                        .unwrap()
                        .destroy_image_view(image_view, None);
                }
            }
        }
        if let Some(swap_chain) = self.swap_chain.take() {
            unsafe {
                self.swap_chain_loader
                    .as_ref()
                    .unwrap()
                    .destroy_swapchain(swap_chain, None);
            }
        }
    }

    fn recreate_swap_chain(&mut self) {
        let (mut width, mut height) = self.window.as_ref().unwrap().get_framebuffer_size();
        while width == 0 || height == 0 {
            (width, height) = self.window.as_ref().unwrap().get_framebuffer_size();
            self.glfw.as_mut().unwrap().wait_events();
        }
        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .device_wait_idle()
                .expect("Failed to wait device idle");
        }

        self.cleanup_swap_chain();

        self.create_swap_chain();
        self.create_image_views();
        self.create_color_resources();
        self.create_depth_resources();
    }

    fn find_memory_type(&self, type_filter: u32, properties: vk::MemoryPropertyFlags) -> u32 {
        let mem_properties = unsafe {
            self.instance
                .as_ref()
                .unwrap()
                .get_physical_device_memory_properties(self.physical_device.unwrap())
        };
        for (i, memory_type) in mem_properties.memory_types.iter().enumerate() {
            if (type_filter & (1 << i)) != 0 && memory_type.property_flags.contains(properties) {
                return i as u32;
            }
        }
        panic!("Failed to find suitable memory type!")
    }

    fn create_buffer(
        &mut self,
        size: vk::DeviceSize,
        usage: vk::BufferUsageFlags,
        memory_properties: vk::MemoryPropertyFlags,
    ) -> (vk::Buffer, vk::DeviceMemory) {
        let buffer_info = vk::BufferCreateInfo {
            size,
            usage,
            sharing_mode: vk::SharingMode::EXCLUSIVE,
            ..Default::default()
        };
        let buffer = unsafe {
            self.device
                .as_ref()
                .unwrap()
                .create_buffer(&buffer_info, None)
                .expect("Failed to create buffer")
        };
        let mem_requirements = unsafe {
            self.device
                .as_ref()
                .unwrap()
                .get_buffer_memory_requirements(buffer)
        };
        let memory_allocate_info = vk::MemoryAllocateInfo {
            allocation_size: mem_requirements.size,
            memory_type_index: self
                .find_memory_type(mem_requirements.memory_type_bits, memory_properties),
            ..Default::default()
        };
        let buffer_memory = unsafe {
            self.device
                .as_ref()
                .unwrap()
                .allocate_memory(&memory_allocate_info, None)
                .expect("Failed to allocate buffer memory")
        };
        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .bind_buffer_memory(buffer, buffer_memory, 0)
                .expect("Failed to bind buffer memory");
        }
        (buffer, buffer_memory)
    }

    fn begin_single_time_commands(&self) -> vk::CommandBuffer {
        let alloc_info = vk::CommandBufferAllocateInfo {
            command_pool: self.command_pool.unwrap(),
            level: vk::CommandBufferLevel::PRIMARY,
            command_buffer_count: 1,
            ..Default::default()
        };
        let command_buffer = unsafe {
            self.device
                .as_ref()
                .unwrap()
                .allocate_command_buffers(&alloc_info)
                .expect("Failed to allocate command buffer")[0]
        };
        let begin_info = vk::CommandBufferBeginInfo {
            s_type: vk::StructureType::COMMAND_BUFFER_BEGIN_INFO,
            flags: vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT,
            ..Default::default()
        };
        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .begin_command_buffer(command_buffer, &begin_info)
                .expect("Failed to begin command buffer");
        }
        command_buffer
    }

    fn end_single_time_commands(&self, command_buffer: vk::CommandBuffer) {
        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .end_command_buffer(command_buffer)
                .expect("Failed to end command buffer");
        }
        let submit_info = vk::SubmitInfo {
            s_type: vk::StructureType::SUBMIT_INFO,
            command_buffer_count: 1,
            p_command_buffers: &command_buffer,
            ..Default::default()
        };
        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .queue_submit(
                    self.graphics_queue.unwrap(),
                    &[submit_info],
                    vk::Fence::null(),
                )
                .expect("Failed to submit copy command buffer");
            self.device
                .as_ref()
                .unwrap()
                .queue_wait_idle(self.graphics_queue.unwrap())
                .expect("Failed to wait queue idle");
        }
    }

    fn copy_buffer(&self, src_buffer: vk::Buffer, dst_buffer: vk::Buffer, size: vk::DeviceSize) {
        let command_buffer = self.begin_single_time_commands();
        unsafe {
            let copy_region = vk::BufferCopy {
                src_offset: 0,
                dst_offset: 0,
                size,
            };
            self.device.as_ref().unwrap().cmd_copy_buffer(
                command_buffer,
                src_buffer,
                dst_buffer,
                &[copy_region],
            );
        }
        self.end_single_time_commands(command_buffer);
        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .free_command_buffers(self.command_pool.unwrap(), &[command_buffer]);
        }
    }

    fn create_vertex_buffer(&mut self) {
        let buffer_size = (std::mem::size_of::<Vertex>() * self.vertices.len()) as u64;

        let (staging_buffer, staging_buffer_memory) = self.create_buffer(
            buffer_size,
            vk::BufferUsageFlags::VERTEX_BUFFER | vk::BufferUsageFlags::TRANSFER_SRC,
            vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
        );

        let data = unsafe {
            self.device
                .as_ref()
                .unwrap()
                .map_memory(
                    staging_buffer_memory,
                    0,
                    buffer_size,
                    vk::MemoryMapFlags::empty(),
                )
                .expect("Failed to map vertex buffer memory") as *mut Vertex
        };
        unsafe {
            std::ptr::copy_nonoverlapping(
                self.vertices.as_ptr(),
                data,
                self.vertices.len() as usize,
            );
        }
        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .unmap_memory(staging_buffer_memory)
        };

        let (vertex_buffer, vertex_buffer_memory) = self.create_buffer(
            buffer_size,
            vk::BufferUsageFlags::VERTEX_BUFFER | vk::BufferUsageFlags::TRANSFER_DST,
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        );
        self.vertex_buffer = Some(vertex_buffer);
        self.vertex_buffer_memory = Some(vertex_buffer_memory);

        self.copy_buffer(staging_buffer, vertex_buffer, buffer_size);

        // Clean up staging buffer
        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .free_memory(staging_buffer_memory, None);
            self.device
                .as_ref()
                .unwrap()
                .destroy_buffer(staging_buffer, None);
        }
    }

    fn create_index_buffer(&mut self) {
        let buffer_size = (std::mem::size_of::<u32>() * self.indices.len()) as u64;

        let (staging_buffer, staging_buffer_memory) = self.create_buffer(
            buffer_size,
            vk::BufferUsageFlags::TRANSFER_SRC,
            vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
        );

        let data = unsafe {
            self.device
                .as_ref()
                .unwrap()
                .map_memory(
                    staging_buffer_memory,
                    0,
                    buffer_size,
                    vk::MemoryMapFlags::empty(),
                )
                .expect("Failed to map vertex buffer memory") as *mut u32
        };
        unsafe {
            std::ptr::copy_nonoverlapping(self.indices.as_ptr(), data, self.indices.len() as usize);
        }
        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .unmap_memory(staging_buffer_memory)
        };

        let (index_buffer, index_buffer_memory) = self.create_buffer(
            buffer_size,
            vk::BufferUsageFlags::INDEX_BUFFER | vk::BufferUsageFlags::TRANSFER_DST,
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        );
        self.index_buffer = Some(index_buffer);
        self.index_buffer_memory = Some(index_buffer_memory);

        self.copy_buffer(staging_buffer, index_buffer, buffer_size);

        // Clean up staging buffer
        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .free_memory(staging_buffer_memory, None);
            self.device
                .as_ref()
                .unwrap()
                .destroy_buffer(staging_buffer, None);
        }
    }

    fn create_descriptor_set_layout(&mut self) {
        let ubo_layout_binding = vk::DescriptorSetLayoutBinding {
            binding: 0,
            descriptor_type: vk::DescriptorType::UNIFORM_BUFFER,
            descriptor_count: 1,
            stage_flags: vk::ShaderStageFlags::VERTEX,
            p_immutable_samplers: std::ptr::null(),
            ..Default::default()
        };
        let sampler_layout_binding = vk::DescriptorSetLayoutBinding {
            binding: 1,
            descriptor_type: vk::DescriptorType::COMBINED_IMAGE_SAMPLER,
            descriptor_count: 1,
            stage_flags: vk::ShaderStageFlags::FRAGMENT,
            p_immutable_samplers: std::ptr::null(),
            ..Default::default()
        };
        let layout_info = vk::DescriptorSetLayoutCreateInfo {
            binding_count: 2,
            p_bindings: [ubo_layout_binding, sampler_layout_binding].as_ptr(),
            ..Default::default()
        };
        self.descriptor_set_layout = Some(unsafe {
            self.device
                .as_ref()
                .unwrap()
                .create_descriptor_set_layout(&layout_info, None)
                .expect("Failed to create descriptor set layout")
        });
    }

    fn create_uniform_buffers(&mut self) {
        self.uniform_buffers = Some(Vec::new());
        self.uniform_buffers_memory = Some(Vec::new());
        for _ in 0..MAX_FRAMES_IN_FLIGHT {
            let (uniform_buffer, uniform_buffer_memory) = self.create_buffer(
                std::mem::size_of::<UniformBufferObject>() as u64,
                vk::BufferUsageFlags::UNIFORM_BUFFER,
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
            );
            self.uniform_buffers.as_mut().unwrap().push(uniform_buffer);
            self.uniform_buffers_memory
                .as_mut()
                .unwrap()
                .push(uniform_buffer_memory);
        }
    }

    fn update_uniform_buffer(&self, current_image: usize) {
        let time = self.instant.elapsed().as_secs_f32();

        let model = glm::ext::rotate(
            &glm::Mat4::one(),
            time * glm::radians(90.0),
            glm::vec3(0.0, 0.0, 1.0),
        );
        let view = glm::ext::look_at(
            glm::vec3(2.0, 2.0, 2.0),
            glm::vec3(0.0, 0.0, 0.0),
            glm::vec3(0.0, 0.0, 1.0),
        );
        let mut proj = glm::ext::perspective(
            self.swap_chain_extent.unwrap().width as f32
                / self.swap_chain_extent.unwrap().height as f32,
            glm::radians(45.0),
            0.1,
            10.0,
        );
        proj.c1.y *= -1.0; // Invert Y coordinate for Vulkan

        let ubo = UniformBufferObject { model, view, proj };

        let data = unsafe {
            self.device
                .as_ref()
                .unwrap()
                .map_memory(
                    self.uniform_buffers_memory.as_ref().unwrap()[current_image],
                    0,
                    std::mem::size_of::<UniformBufferObject>() as u64,
                    vk::MemoryMapFlags::empty(),
                )
                .expect("Failed to map uniform buffer memory")
                as *mut UniformBufferObject
        };
        unsafe {
            std::ptr::copy_nonoverlapping(&ubo, data, 1);
            self.device
                .as_ref()
                .unwrap()
                .unmap_memory(self.uniform_buffers_memory.as_ref().unwrap()[current_image]);
        }
    }

    fn create_descriptor_pool(&mut self) {
        let pool_size = [
            vk::DescriptorPoolSize {
                ty: vk::DescriptorType::UNIFORM_BUFFER,
                descriptor_count: MAX_FRAMES_IN_FLIGHT as u32,
            },
            vk::DescriptorPoolSize {
                ty: vk::DescriptorType::COMBINED_IMAGE_SAMPLER,
                descriptor_count: MAX_FRAMES_IN_FLIGHT as u32,
            },
        ];
        let pool_info = vk::DescriptorPoolCreateInfo {
            pool_size_count: pool_size.len() as u32,
            p_pool_sizes: pool_size.as_ptr(),
            max_sets: MAX_FRAMES_IN_FLIGHT as u32,
            ..Default::default()
        };
        self.descriptor_pool = Some(unsafe {
            self.device
                .as_ref()
                .unwrap()
                .create_descriptor_pool(&pool_info, None)
                .expect("Failed to create descriptor pool")
        });
    }

    fn create_descriptor_sets(&mut self) {
        let layouts = vec![self.descriptor_set_layout.unwrap(); MAX_FRAMES_IN_FLIGHT];
        let alloc_info = vk::DescriptorSetAllocateInfo {
            descriptor_pool: self.descriptor_pool.unwrap(),
            descriptor_set_count: MAX_FRAMES_IN_FLIGHT as u32,
            p_set_layouts: layouts.as_ptr(),
            ..Default::default()
        };
        self.descriptor_sets = Some(unsafe {
            self.device
                .as_ref()
                .unwrap()
                .allocate_descriptor_sets(&alloc_info)
                .expect("Failed to allocate descriptor sets")
        });

        for i in 0..MAX_FRAMES_IN_FLIGHT {
            let buffer_info = vk::DescriptorBufferInfo {
                buffer: self.uniform_buffers.as_ref().unwrap()[i],
                offset: 0,
                range: std::mem::size_of::<UniformBufferObject>() as u64,
            };
            let image_info = vk::DescriptorImageInfo {
                image_layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                image_view: self.texture_image_view.unwrap(),
                sampler: self.texture_sampler.unwrap(),
            };
            let descriptor_writes = [
                vk::WriteDescriptorSet {
                    dst_set: self.descriptor_sets.as_ref().unwrap()[i],
                    dst_binding: 0,
                    dst_array_element: 0,
                    descriptor_count: 1,
                    descriptor_type: vk::DescriptorType::UNIFORM_BUFFER,
                    p_buffer_info: &buffer_info,
                    ..Default::default()
                },
                vk::WriteDescriptorSet {
                    dst_set: self.descriptor_sets.as_ref().unwrap()[i],
                    dst_binding: 1,
                    dst_array_element: 0,
                    descriptor_count: 1,
                    descriptor_type: vk::DescriptorType::COMBINED_IMAGE_SAMPLER,
                    p_image_info: &image_info,
                    ..Default::default()
                },
            ];
            unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .update_descriptor_sets(&descriptor_writes, &[]);
            }
        }
    }

    fn create_image(
        &mut self,
        width: u32,
        height: u32,
        mip_levels: u32,
        num_samples: vk::SampleCountFlags,
        format: vk::Format,
        tiling: vk::ImageTiling,
        usage: vk::ImageUsageFlags,
        properties: vk::MemoryPropertyFlags,
    ) -> (vk::Image, vk::DeviceMemory) {
        let image_info = vk::ImageCreateInfo {
            s_type: vk::StructureType::IMAGE_CREATE_INFO,
            image_type: vk::ImageType::TYPE_2D,
            format,
            extent: vk::Extent3D {
                width,
                height,
                depth: 1,
            },
            mip_levels: mip_levels,
            array_layers: 1,
            samples: num_samples,
            tiling,
            usage,
            sharing_mode: vk::SharingMode::EXCLUSIVE,
            initial_layout: vk::ImageLayout::UNDEFINED,
            ..Default::default()
        };

        let texture_image = unsafe {
            self.device
                .as_ref()
                .unwrap()
                .create_image(&image_info, None)
                .expect("Failed to create texture image")
        };

        let mem_reqs = unsafe {
            self.device
                .as_ref()
                .unwrap()
                .get_image_memory_requirements(texture_image)
        };
        let mem_alloc = vk::MemoryAllocateInfo {
            allocation_size: mem_reqs.size,
            memory_type_index: self.find_memory_type(mem_reqs.memory_type_bits, properties),
            ..Default::default()
        };
        let texture_image_memory = unsafe {
            self.device
                .as_ref()
                .unwrap()
                .allocate_memory(&mem_alloc, None)
                .expect("Failed to allocate texture image memory")
        };

        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .bind_image_memory(texture_image, texture_image_memory, 0)
                .expect("Failed to bind texture image memory");
        }

        (texture_image, texture_image_memory)
    }

    fn create_texture_image(&mut self) {
        let img = image::open(TEXTURE_PATH).unwrap().to_rgba8();
        let (tex_width, tex_height) = img.dimensions();
        let tex_data = img.into_raw();
        let tex_channels = 4;
        self.mip_levels = glm::log2(std::cmp::max(tex_width, tex_height) as f32).floor() as u32 + 1;

        let (staging_buffer, staging_buffer_memory) = self.create_buffer(
            (tex_width * tex_height * tex_channels) as u64,
            vk::BufferUsageFlags::TRANSFER_SRC,
            vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
        );
        unsafe {
            let data = self
                .device
                .as_ref()
                .unwrap()
                .map_memory(
                    staging_buffer_memory,
                    0,
                    (tex_width * tex_height * tex_channels) as u64,
                    vk::MemoryMapFlags::empty(),
                )
                .expect("Failed to map texture memory") as *mut u8;
            std::ptr::copy_nonoverlapping(
                tex_data.as_ptr(),
                data,
                (tex_width * tex_height * tex_channels) as usize,
            );
            self.device
                .as_ref()
                .unwrap()
                .unmap_memory(staging_buffer_memory);
        }

        let (texture_image, texture_image_memory) = self.create_image(
            tex_width,
            tex_height,
            self.mip_levels,
            vk::SampleCountFlags::TYPE_1,
            vk::Format::R8G8B8A8_SRGB,
            vk::ImageTiling::OPTIMAL,
            vk::ImageUsageFlags::TRANSFER_DST
                | vk::ImageUsageFlags::SAMPLED
                | vk::ImageUsageFlags::TRANSFER_SRC,
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        );
        self.texture_image = Some(texture_image);
        self.texture_image_memory = Some(texture_image_memory);

        self.transition_image_texture_layout(
            texture_image,
            vk::ImageLayout::UNDEFINED,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            self.mip_levels,
        );
        self.copy_buffer_to_image(staging_buffer, texture_image, tex_width, tex_height);
        // self.transition_image_texture_layout(
        //     texture_image,
        //     vk::ImageLayout::TRANSFER_DST_OPTIMAL,
        //     vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
        //     self.mip_levels,
        // );
        self.generate_mip_maps(
            texture_image,
            vk::Format::R8G8B8A8_SRGB,
            tex_width,
            tex_height,
            self.mip_levels,
        );

        // Clean up staging buffer
        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .free_memory(staging_buffer_memory, None);
            self.device
                .as_ref()
                .unwrap()
                .destroy_buffer(staging_buffer, None);
        }
    }

    fn transition_image_texture_layout(
        &self,
        image: vk::Image,
        old_layout: vk::ImageLayout,
        new_layout: vk::ImageLayout,
        mip_levels: u32,
    ) {
        let command_buffer = self.begin_single_time_commands();

        let mut barrier = vk::ImageMemoryBarrier {
            old_layout,
            new_layout,
            src_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
            dst_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
            image,
            subresource_range: vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                base_mip_level: 0,
                level_count: mip_levels,
                base_array_layer: 0,
                layer_count: 1,
            },
            src_access_mask: vk::AccessFlags::empty(),
            dst_access_mask: vk::AccessFlags::empty(),
            ..Default::default()
        };

        let source_stage;
        let destination_stage;

        if new_layout == vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL {
            barrier.subresource_range.aspect_mask = vk::ImageAspectFlags::DEPTH;

            if self.has_stencil_component(self.find_depth_format()) {
                barrier.subresource_range.aspect_mask |= vk::ImageAspectFlags::STENCIL;
            }
        } else {
            barrier.subresource_range.aspect_mask = vk::ImageAspectFlags::COLOR;
        }

        if old_layout == vk::ImageLayout::UNDEFINED
            && new_layout == vk::ImageLayout::TRANSFER_DST_OPTIMAL
        {
            barrier.src_access_mask = vk::AccessFlags::empty();
            barrier.dst_access_mask = vk::AccessFlags::TRANSFER_WRITE;
            source_stage = vk::PipelineStageFlags::TOP_OF_PIPE;
            destination_stage = vk::PipelineStageFlags::TRANSFER;
        } else if old_layout == vk::ImageLayout::TRANSFER_DST_OPTIMAL
            && new_layout == vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL
        {
            barrier.src_access_mask = vk::AccessFlags::TRANSFER_WRITE;
            barrier.dst_access_mask = vk::AccessFlags::SHADER_READ;
            source_stage = vk::PipelineStageFlags::TRANSFER;
            destination_stage = vk::PipelineStageFlags::FRAGMENT_SHADER;
        } else if old_layout == vk::ImageLayout::UNDEFINED
            && new_layout == vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL
        {
            barrier.src_access_mask = vk::AccessFlags::empty();
            barrier.dst_access_mask = vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_READ
                | vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE;
            source_stage = vk::PipelineStageFlags::TOP_OF_PIPE;
            destination_stage = vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS;
        } else {
            panic!("Unsupported layout transition!")
        }

        unsafe {
            self.device.as_ref().unwrap().cmd_pipeline_barrier(
                command_buffer,
                source_stage,
                destination_stage,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[barrier],
            );
        }

        self.end_single_time_commands(command_buffer);
        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .free_command_buffers(self.command_pool.unwrap(), &[command_buffer]);
        }
    }

    fn copy_buffer_to_image(&self, buffer: vk::Buffer, image: vk::Image, width: u32, height: u32) {
        let command_buffer = self.begin_single_time_commands();

        let region = vk::BufferImageCopy {
            buffer_offset: 0,
            buffer_row_length: 0,
            buffer_image_height: 0,
            image_subresource: vk::ImageSubresourceLayers {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                mip_level: 0,
                base_array_layer: 0,
                layer_count: 1,
            },
            image_offset: vk::Offset3D { x: 0, y: 0, z: 0 },
            image_extent: vk::Extent3D {
                width,
                height,
                depth: 1,
            },
        };

        unsafe {
            self.device.as_ref().unwrap().cmd_copy_buffer_to_image(
                command_buffer,
                buffer,
                image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &[region],
            );
        }

        self.end_single_time_commands(command_buffer);
        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .free_command_buffers(self.command_pool.unwrap(), &[command_buffer]);
        }
    }

    fn create_texture_image_view(&mut self) {
        self.texture_image_view = Some(self.create_image_view(
            self.texture_image.unwrap(),
            vk::Format::R8G8B8A8_SRGB,
            self.mip_levels,
            vk::ImageAspectFlags::COLOR,
        ));
    }

    fn create_texture_sampler(&mut self) {
        let properties = unsafe {
            self.instance
                .as_ref()
                .unwrap()
                .get_physical_device_properties(self.physical_device.unwrap())
        };
        let sampler_info = vk::SamplerCreateInfo {
            s_type: vk::StructureType::SAMPLER_CREATE_INFO,
            mag_filter: vk::Filter::LINEAR,
            min_filter: vk::Filter::LINEAR,
            address_mode_u: vk::SamplerAddressMode::REPEAT,
            address_mode_v: vk::SamplerAddressMode::REPEAT,
            address_mode_w: vk::SamplerAddressMode::REPEAT,
            anisotropy_enable: vk::TRUE,
            max_anisotropy: properties.limits.max_sampler_anisotropy,
            border_color: vk::BorderColor::INT_OPAQUE_BLACK,
            unnormalized_coordinates: vk::FALSE,
            compare_enable: vk::FALSE,
            compare_op: vk::CompareOp::ALWAYS,
            mipmap_mode: vk::SamplerMipmapMode::LINEAR,
            mip_lod_bias: 0.0,
            ..Default::default()
        };
        self.texture_sampler = Some(unsafe {
            self.device
                .as_ref()
                .unwrap()
                .create_sampler(&sampler_info, None)
                .expect("Failed to create texture sampler")
        });
    }

    fn find_supported_format(
        &self,
        candidates: &[vk::Format],
        tiling: vk::ImageTiling,
        features: vk::FormatFeatureFlags,
    ) -> vk::Format {
        for &format in candidates {
            let props = unsafe {
                self.instance
                    .as_ref()
                    .unwrap()
                    .get_physical_device_format_properties(self.physical_device.unwrap(), format)
            };
            if tiling == vk::ImageTiling::LINEAR && props.linear_tiling_features.contains(features)
            {
                return format;
            } else if tiling == vk::ImageTiling::OPTIMAL
                && props.optimal_tiling_features.contains(features)
            {
                return format;
            }
        }
        panic!("Failed to find supported format!")
    }

    fn find_depth_format(&self) -> vk::Format {
        self.find_supported_format(
            &[
                vk::Format::D32_SFLOAT,
                vk::Format::D32_SFLOAT_S8_UINT,
                vk::Format::D24_UNORM_S8_UINT,
            ],
            vk::ImageTiling::OPTIMAL,
            vk::FormatFeatureFlags::DEPTH_STENCIL_ATTACHMENT,
        )
    }

    fn has_stencil_component(&self, format: vk::Format) -> bool {
        format == vk::Format::D32_SFLOAT_S8_UINT || format == vk::Format::D24_UNORM_S8_UINT
    }

    fn create_depth_resources(&mut self) {
        let format = self.find_depth_format();
        let (depth_image, depth_image_memory) = self.create_image(
            self.swap_chain_extent.unwrap().width,
            self.swap_chain_extent.unwrap().height,
            1,
            self.msaa_samples,
            format,
            vk::ImageTiling::OPTIMAL,
            vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT,
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        );
        self.depth_image = Some(depth_image);
        self.depth_image_memory = Some(depth_image_memory);
        self.depth_image_view =
            Some(self.create_image_view(depth_image, format, 1, vk::ImageAspectFlags::DEPTH));
    }

    fn load_model(&mut self) {
        let (models, _materials) = tobj::load_obj(
            std::path::Path::new(MODEL_PATH),
            &tobj::LoadOptions::default(),
        )
        .expect("Failed to load model");

        self.vertices.clear();
        self.indices.clear();

        let mut unique_vertices = std::collections::HashMap::<Vertex, u32>::new();

        for model in models {
            let mesh = model.mesh;
            let positions = mesh.positions;
            let texcoords = mesh.texcoords;

            for index in mesh.indices {
                let i = index as usize;
                let pi = i * 3;
                let pos = glm::vec3(positions[pi], positions[pi + 1], positions[pi + 2]);

                let tex = if !texcoords.is_empty() {
                    let ti = i * 2;
                    glm::vec2(texcoords[ti], 1.0f32 - texcoords[ti + 1])
                } else {
                    glm::vec2(0.0, 0.0)
                };

                let vertex = Vertex {
                    pos,
                    color: glm::vec3(1.0, 1.0, 1.0),
                    tex_coord: tex,
                };

                if unique_vertices.contains_key(&vertex) {
                    self.indices.push(*unique_vertices.get(&vertex).unwrap());
                } else {
                    let vertex_index = self.vertices.len() as u32;
                    self.vertices.push(vertex);
                    unique_vertices.insert(vertex, vertex_index);
                    self.indices.push(vertex_index);
                }
            }
        }
    }

    fn generate_mip_maps(
        &mut self,
        image: vk::Image,
        format: vk::Format,
        tex_width: u32,
        tex_height: u32,
        mip_levels: u32,
    ) {
        let format_properties = unsafe {
            self.instance
                .as_ref()
                .unwrap()
                .get_physical_device_format_properties(self.physical_device.unwrap(), format)
        };
        if !format_properties
            .optimal_tiling_features
            .contains(vk::FormatFeatureFlags::SAMPLED_IMAGE_FILTER_LINEAR)
        {
            panic!("Texture image format does not support linear blitting!");
        }

        let command_buffer = self.begin_single_time_commands();

        let mut mip_width = tex_width as i32;
        let mut mip_height = tex_height as i32;

        for i in 1..mip_levels {
            // Transition mip (i-1) from TRANSFER_DST -> TRANSFER_SRC
            let barrier_dst_to_src = vk::ImageMemoryBarrier {
                src_access_mask: vk::AccessFlags::TRANSFER_WRITE,
                dst_access_mask: vk::AccessFlags::TRANSFER_READ,
                old_layout: vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                new_layout: vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                src_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
                dst_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
                image,
                subresource_range: vk::ImageSubresourceRange {
                    aspect_mask: vk::ImageAspectFlags::COLOR,
                    base_mip_level: i - 1,
                    level_count: 1,
                    base_array_layer: 0,
                    layer_count: 1,
                },
                ..Default::default()
            };

            unsafe {
                self.device.as_ref().unwrap().cmd_pipeline_barrier(
                    command_buffer,
                    vk::PipelineStageFlags::TRANSFER,
                    vk::PipelineStageFlags::TRANSFER,
                    vk::DependencyFlags::empty(),
                    &[],
                    &[],
                    &[barrier_dst_to_src],
                );
            }

            // Blit from mip (i-1) -> mip i
            let blit = vk::ImageBlit {
                src_subresource: vk::ImageSubresourceLayers {
                    aspect_mask: vk::ImageAspectFlags::COLOR,
                    mip_level: i - 1,
                    base_array_layer: 0,
                    layer_count: 1,
                },
                src_offsets: [
                    vk::Offset3D { x: 0, y: 0, z: 0 },
                    vk::Offset3D {
                        x: mip_width,
                        y: mip_height,
                        z: 1,
                    },
                ],
                dst_subresource: vk::ImageSubresourceLayers {
                    aspect_mask: vk::ImageAspectFlags::COLOR,
                    mip_level: i,
                    base_array_layer: 0,
                    layer_count: 1,
                },
                dst_offsets: [
                    vk::Offset3D { x: 0, y: 0, z: 0 },
                    vk::Offset3D {
                        x: if mip_width > 1 { mip_width / 2 } else { 1 },
                        y: if mip_height > 1 { mip_height / 2 } else { 1 },
                        z: 1,
                    },
                ],
            };

            unsafe {
                self.device.as_ref().unwrap().cmd_blit_image(
                    command_buffer,
                    image,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    image,
                    vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                    &[blit],
                    vk::Filter::LINEAR,
                );
            }

            // Transition mip (i-1) from TRANSFER_SRC -> SHADER_READ_ONLY_OPTIMAL
            let barrier_src_to_read = vk::ImageMemoryBarrier {
                src_access_mask: vk::AccessFlags::TRANSFER_READ,
                dst_access_mask: vk::AccessFlags::SHADER_READ,
                old_layout: vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                new_layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                src_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
                dst_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
                image,
                subresource_range: vk::ImageSubresourceRange {
                    aspect_mask: vk::ImageAspectFlags::COLOR,
                    base_mip_level: i - 1,
                    level_count: 1,
                    base_array_layer: 0,
                    layer_count: 1,
                },
                ..Default::default()
            };

            unsafe {
                self.device.as_ref().unwrap().cmd_pipeline_barrier(
                    command_buffer,
                    vk::PipelineStageFlags::TRANSFER,
                    vk::PipelineStageFlags::FRAGMENT_SHADER,
                    vk::DependencyFlags::empty(),
                    &[],
                    &[],
                    &[barrier_src_to_read],
                );
            }

            if mip_width > 1 {
                mip_width /= 2;
            }
            if mip_height > 1 {
                mip_height /= 2;
            }
        }

        // Transition last mip level (mip_levels - 1) from TRANSFER_DST -> SHADER_READ_ONLY_OPTIMAL
        let barrier_last = vk::ImageMemoryBarrier {
            src_access_mask: vk::AccessFlags::TRANSFER_WRITE,
            dst_access_mask: vk::AccessFlags::SHADER_READ,
            old_layout: vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            new_layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
            src_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
            dst_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
            image,
            subresource_range: vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                base_mip_level: mip_levels - 1,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            },
            ..Default::default()
        };
        unsafe {
            self.device.as_ref().unwrap().cmd_pipeline_barrier(
                command_buffer,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::FRAGMENT_SHADER,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[barrier_last],
            );
        }

        self.end_single_time_commands(command_buffer);

        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .free_command_buffers(self.command_pool.unwrap(), &[command_buffer]);
        }
    }

    fn get_max_usable_sample_count(&self) -> vk::SampleCountFlags {
        let properties = unsafe {
            self.instance
                .as_ref()
                .unwrap()
                .get_physical_device_properties(self.physical_device.unwrap())
        };
        let counts = properties.limits.framebuffer_color_sample_counts
            & properties.limits.framebuffer_depth_sample_counts;
        if counts.contains(vk::SampleCountFlags::TYPE_64) {
            vk::SampleCountFlags::TYPE_64
        } else if counts.contains(vk::SampleCountFlags::TYPE_32) {
            vk::SampleCountFlags::TYPE_32
        } else if counts.contains(vk::SampleCountFlags::TYPE_16) {
            vk::SampleCountFlags::TYPE_16
        } else if counts.contains(vk::SampleCountFlags::TYPE_8) {
            vk::SampleCountFlags::TYPE_8
        } else if counts.contains(vk::SampleCountFlags::TYPE_4) {
            vk::SampleCountFlags::TYPE_4
        } else if counts.contains(vk::SampleCountFlags::TYPE_2) {
            vk::SampleCountFlags::TYPE_2
        } else {
            vk::SampleCountFlags::TYPE_1
        }
    }

    fn create_color_resources(&mut self) {
        let color_format = self.swap_chain_image_format.unwrap();
        let (color_image, color_image_memory) = self.create_image(
            self.swap_chain_extent.unwrap().width,
            self.swap_chain_extent.unwrap().height,
            1,
            self.msaa_samples,
            color_format,
            vk::ImageTiling::OPTIMAL,
            vk::ImageUsageFlags::TRANSIENT_ATTACHMENT | vk::ImageUsageFlags::COLOR_ATTACHMENT,
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        );
        self.color_image = Some(color_image);
        self.color_image_memory = Some(color_image_memory);
        self.color_image_view =
            Some(self.create_image_view(color_image, color_format, 1, vk::ImageAspectFlags::COLOR));
    }

    fn main_loop(&mut self) {
        while !self.window.as_ref().unwrap().should_close() {
            self.glfw.as_mut().unwrap().poll_events();
            self.draw_frame();
        }

        unsafe {
            self.device
                .as_ref()
                .unwrap()
                .device_wait_idle()
                .expect("Failed to wait device idle");
        }
    }
}

impl Drop for Vulkan {
    fn drop(&mut self) {
        if let Some(in_flight_fences) = self.in_flight_fences.take() {
            unsafe {
                for in_flight_fence in in_flight_fences {
                    self.device
                        .as_ref()
                        .unwrap()
                        .destroy_fence(in_flight_fence, None);
                }
            }
        }
        if let Some(render_finished_semaphores) = self.render_finished_semaphores.take() {
            unsafe {
                for render_finished_semaphore in render_finished_semaphores {
                    self.device
                        .as_ref()
                        .unwrap()
                        .destroy_semaphore(render_finished_semaphore, None);
                }
            }
        }
        if let Some(present_complete_semaphores) = self.present_complete_semaphores.take() {
            unsafe {
                for present_complete_semaphore in present_complete_semaphores {
                    self.device
                        .as_ref()
                        .unwrap()
                        .destroy_semaphore(present_complete_semaphore, None);
                }
            }
        }
        if let Some(descriptor_pool) = self.descriptor_pool.take() {
            unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .destroy_descriptor_pool(descriptor_pool, None);
            }
        }
        if let Some(uniform_buffers_memory) = self.uniform_buffers_memory.take() {
            for uniform_buffer_memory in uniform_buffers_memory {
                unsafe {
                    self.device
                        .as_ref()
                        .unwrap()
                        .free_memory(uniform_buffer_memory, None);
                }
            }
        }
        if let Some(uniform_buffers) = self.uniform_buffers.take() {
            for uniform_buffer in uniform_buffers {
                unsafe {
                    self.device
                        .as_ref()
                        .unwrap()
                        .destroy_buffer(uniform_buffer, None);
                }
            }
        }
        if let Some(index_buffer_memory) = self.index_buffer_memory.take() {
            unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .free_memory(index_buffer_memory, None);
            }
        }
        if let Some(index_buffer) = self.index_buffer.take() {
            unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .destroy_buffer(index_buffer, None);
            }
        }
        if let Some(vertex_buffer_memory) = self.vertex_buffer_memory.take() {
            unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .free_memory(vertex_buffer_memory, None);
            }
        }
        if let Some(vertex_buffer) = self.vertex_buffer.take() {
            unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .destroy_buffer(vertex_buffer, None);
            }
        }
        if let Some(texture_sampler) = self.texture_sampler.take() {
            unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .destroy_sampler(texture_sampler, None);
            }
        }
        if let Some(texture_image_view) = self.texture_image_view.take() {
            unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .destroy_image_view(texture_image_view, None);
            }
        }
        if let Some(texture_image_memory) = self.texture_image_memory.take() {
            unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .free_memory(texture_image_memory, None);
            }
        }
        if let Some(texture_image) = self.texture_image.take() {
            unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .destroy_image(texture_image, None);
            }
        }
        if let Some(command_pool) = self.command_pool.take() {
            unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .destroy_command_pool(command_pool, None);
            }
        }
        if let Some(graphics_pipeline) = self.graphics_pipeline.take() {
            unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .destroy_pipeline(graphics_pipeline, None);
            }
        }
        if let Some(pipeline_layout) = self.pipeline_layout.take() {
            unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .destroy_pipeline_layout(pipeline_layout, None);
            }
        }
        if let Some(descriptor_set_layout) = self.descriptor_set_layout.take() {
            unsafe {
                self.device
                    .as_ref()
                    .unwrap()
                    .destroy_descriptor_set_layout(descriptor_set_layout, None);
            }
        }
        self.cleanup_swap_chain();
        if let Some(device) = self.device.take() {
            unsafe {
                device.destroy_device(None);
            }
        }
        if let Some(surface) = self.surface.take() {
            unsafe {
                self.surface_loader
                    .as_ref()
                    .unwrap()
                    .destroy_surface(surface, None);
            }
        }
        if let Some(instance) = self.instance.take() {
            unsafe {
                instance.destroy_instance(None);
            }
        }
    }
}
