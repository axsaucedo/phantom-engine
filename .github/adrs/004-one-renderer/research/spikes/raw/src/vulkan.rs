use crate::{MOST, Shape, Shapes, straight};
use ash::{khr, vk};
use scenes::{Draw, bench::Back};

pub struct Vulkan {
    shapes: Shapes,
    _entry: ash::Entry,
    device: ash::Device,
    queue: vk::Queue,
    memory: vk::PhysicalDeviceMemoryProperties,
    name: String,
    pass: vk::RenderPass,
    layout: vk::PipelineLayout,
    plan: vk::Pipeline,
    work: vk::CommandBuffer,
    done: vk::Fence,
    /// The shapes, in memory that both can reach.
    room: (vk::Buffer, *mut u8),
    picture: Option<Picture>,
}

struct Picture { size: (u32, u32), image: vk::Image, memory: [vk::DeviceMemory; 2], view: vk::ImageView, frame: vk::Framebuffer, back: vk::Buffer, data: *const u8 }

fn say(e: vk::Result) -> String { format!("Vulkan: {e}") }

const FORMAT: vk::Format = vk::Format::R8G8B8A8_UNORM;

pub fn open() -> Result<Vulkan, String> {
    // SAFETY: each struct lives through the call that reads it, and each handle comes from the device that it is used with.
    unsafe {
        let entry = ash::Entry::load().map_err(|e| e.to_string())?;
        let app = vk::ApplicationInfo::default().api_version(vk::API_VERSION_1_1);
        // A Vulkan over Metal has gaps, and is only named to a program that says that it knows.
        let gaps = cfg!(target_os = "macos");
        let more = if gaps { vec![khr::portability_enumeration::NAME.as_ptr()] } else { vec![] };
        let flags = if gaps { vk::InstanceCreateFlags::ENUMERATE_PORTABILITY_KHR } else { Default::default() };
        let instance = entry.create_instance(&vk::InstanceCreateInfo::default().application_info(&app).enabled_extension_names(&more).flags(flags), None).map_err(say)?;
        let card = *instance.enumerate_physical_devices().map_err(say)?.first().ok_or("no device for Vulkan")?;
        let name = instance.get_physical_device_properties(card).device_name_as_c_str().unwrap_or(c"?").to_string_lossy().into_owned();
        let family = instance.get_physical_device_queue_family_properties(card).iter().position(|q| q.queue_flags.contains(vk::QueueFlags::GRAPHICS)).ok_or("no queue")? as u32;
        let queues = [vk::DeviceQueueCreateInfo::default().queue_family_index(family).queue_priorities(&[1.0])];
        let more = if gaps { vec![khr::portability_subset::NAME.as_ptr()] } else { vec![] };
        let device = instance.create_device(card, &vk::DeviceCreateInfo::default().queue_create_infos(&queues).enabled_extension_names(&more), None).map_err(say)?;
        let memory = instance.get_physical_device_memory_properties(card);

        let colour = [vk::AttachmentDescription::default().format(FORMAT).samples(vk::SampleCountFlags::TYPE_1).load_op(vk::AttachmentLoadOp::CLEAR).store_op(vk::AttachmentStoreOp::STORE).initial_layout(vk::ImageLayout::UNDEFINED).final_layout(vk::ImageLayout::TRANSFER_SRC_OPTIMAL)];
        let to = [vk::AttachmentReference { attachment: 0, layout: vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL }];
        let parts = [vk::SubpassDescription::default().pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS).color_attachments(&to)];
        // The copy waits until the picture is drawn.
        let waits = [vk::SubpassDependency { src_subpass: 0, dst_subpass: vk::SUBPASS_EXTERNAL, src_stage_mask: vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT, dst_stage_mask: vk::PipelineStageFlags::TRANSFER, src_access_mask: vk::AccessFlags::COLOR_ATTACHMENT_WRITE, dst_access_mask: vk::AccessFlags::TRANSFER_READ, ..Default::default() }];
        let pass = device.create_render_pass(&vk::RenderPassCreateInfo::default().attachments(&colour).subpasses(&parts).dependencies(&waits), None).map_err(say)?;

        let shader = |code: &[u8]| {
            let words = ash::util::read_spv(&mut std::io::Cursor::new(code)).expect("SPIR-V");
            device.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&words), None).map_err(say)
        };
        let stages = [(vk::ShaderStageFlags::VERTEX, shader(include_bytes!("shape.vert.spv"))?), (vk::ShaderStageFlags::FRAGMENT, shader(include_bytes!("shape.frag.spv"))?)].map(|(s, m)| vk::PipelineShaderStageCreateInfo::default().stage(s).module(m).name(c"main"));
        let push = [vk::PushConstantRange { stage_flags: vk::ShaderStageFlags::VERTEX, offset: 0, size: 8 }];
        let layout = device.create_pipeline_layout(&vk::PipelineLayoutCreateInfo::default().push_constant_ranges(&push), None).map_err(say)?;
        let each = [vk::VertexInputBindingDescription { binding: 0, stride: size_of::<Shape>() as u32, input_rate: vk::VertexInputRate::INSTANCE }];
        let fields: Vec<_> = (0..4).map(|i| vk::VertexInputAttributeDescription { location: i, binding: 0, format: vk::Format::R32G32B32A32_SFLOAT, offset: i * 16 }).collect();
        let input = vk::PipelineVertexInputStateCreateInfo::default().vertex_binding_descriptions(&each).vertex_attribute_descriptions(&fields);
        let strip = vk::PipelineInputAssemblyStateCreateInfo::default().topology(vk::PrimitiveTopology::TRIANGLE_STRIP);
        let view = vk::PipelineViewportStateCreateInfo::default().viewport_count(1).scissor_count(1);
        let raster = vk::PipelineRasterizationStateCreateInfo::default().line_width(1.0);
        let samples = vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(vk::SampleCountFlags::TYPE_1);
        let (one, rest) = (vk::BlendFactor::ONE, vk::BlendFactor::ONE_MINUS_SRC_ALPHA);
        let over = [vk::PipelineColorBlendAttachmentState::default().blend_enable(true).src_color_blend_factor(one).dst_color_blend_factor(rest).src_alpha_blend_factor(one).dst_alpha_blend_factor(rest).color_write_mask(vk::ColorComponentFlags::RGBA)];
        let blend = vk::PipelineColorBlendStateCreateInfo::default().attachments(&over);
        let later = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&[vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR]);
        let plan = vk::GraphicsPipelineCreateInfo::default().stages(&stages).vertex_input_state(&input).input_assembly_state(&strip).viewport_state(&view).rasterization_state(&raster).multisample_state(&samples).color_blend_state(&blend).dynamic_state(&later).layout(layout).render_pass(pass);
        let plan = device.create_graphics_pipelines(vk::PipelineCache::null(), &[plan], None).map_err(|e| say(e.1))?[0];

        let pool = device.create_command_pool(&vk::CommandPoolCreateInfo::default().queue_family_index(family).flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER), None).map_err(say)?;
        let work = device.allocate_command_buffers(&vk::CommandBufferAllocateInfo::default().command_pool(pool).command_buffer_count(1)).map_err(say)?[0];
        let done = device.create_fence(&Default::default(), None).map_err(say)?;
        let (buffer, _, data) = shared(&device, &memory, (MOST * size_of::<Shape>()) as u64, vk::BufferUsageFlags::VERTEX_BUFFER)?;
        Ok(Vulkan { shapes: Shapes::default(), _entry: entry, queue: device.get_device_queue(family, 0), device, memory, name, pass, layout, plan, work, done, room: (buffer, data), picture: None })
    }
}

fn kind(all: &vk::PhysicalDeviceMemoryProperties, fits: u32, wants: &[vk::MemoryPropertyFlags]) -> Result<u32, String> {
    wants.iter().find_map(|w| (0..all.memory_type_count).find(|i| fits >> i & 1 == 1 && all.memory_types[*i as usize].property_flags.contains(*w))).ok_or("no memory that fits".into())
}

/// A buffer that the processor sees too.
unsafe fn shared(device: &ash::Device, all: &vk::PhysicalDeviceMemoryProperties, size: u64, usage: vk::BufferUsageFlags) -> Result<(vk::Buffer, vk::DeviceMemory, *mut u8), String> {
    use vk::MemoryPropertyFlags as M;
    unsafe {
        let buffer = device.create_buffer(&vk::BufferCreateInfo::default().size(size).usage(usage), None).map_err(say)?;
        let need = device.get_buffer_memory_requirements(buffer);
        let seen = M::HOST_VISIBLE | M::HOST_COHERENT;
        let kind = kind(all, need.memory_type_bits, &[seen | M::HOST_CACHED, seen])?;
        let memory = device.allocate_memory(&vk::MemoryAllocateInfo::default().allocation_size(need.size).memory_type_index(kind), None).map_err(say)?;
        device.bind_buffer_memory(buffer, memory, 0).map_err(say)?;
        Ok((buffer, memory, device.map_memory(memory, 0, size, Default::default()).map_err(say)?.cast()))
    }
}

impl Vulkan {
    unsafe fn picture(&self, (w, h): (u32, u32)) -> Result<Picture, String> {
        let d = &self.device;
        unsafe {
            let image = d.create_image(&vk::ImageCreateInfo::default().image_type(vk::ImageType::TYPE_2D).format(FORMAT).extent(vk::Extent3D { width: w, height: h, depth: 1 }).mip_levels(1).array_layers(1).samples(vk::SampleCountFlags::TYPE_1).usage(vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::TRANSFER_SRC), None).map_err(say)?;
            let need = d.get_image_memory_requirements(image);
            let kind = kind(&self.memory, need.memory_type_bits, &[vk::MemoryPropertyFlags::DEVICE_LOCAL])?;
            let own = d.allocate_memory(&vk::MemoryAllocateInfo::default().allocation_size(need.size).memory_type_index(kind), None).map_err(say)?;
            d.bind_image_memory(image, own, 0).map_err(say)?;
            let range = vk::ImageSubresourceRange { aspect_mask: vk::ImageAspectFlags::COLOR, level_count: 1, layer_count: 1, ..Default::default() };
            let view = d.create_image_view(&vk::ImageViewCreateInfo::default().image(image).view_type(vk::ImageViewType::TYPE_2D).format(FORMAT).subresource_range(range), None).map_err(say)?;
            let frame = d.create_framebuffer(&vk::FramebufferCreateInfo::default().render_pass(self.pass).attachments(&[view]).width(w).height(h).layers(1), None).map_err(say)?;
            let (back, memory, data) = shared(d, &self.memory, w as u64 * h as u64 * 4, vk::BufferUsageFlags::TRANSFER_DST)?;
            Ok(Picture { size: (w, h), image, memory: [own, memory], view, frame, back, data })
        }
    }
}

impl Back for Vulkan {
    fn device(&self) -> String { self.name.clone() }
    fn size(&mut self, size: (u32, u32)) {
        // SAFETY: pixels() waits for the card, so nothing uses the old picture any more.
        unsafe {
            if let Some(p) = self.picture.take() {
                self.device.destroy_framebuffer(p.frame, None);
                self.device.destroy_image_view(p.view, None);
                self.device.destroy_image(p.image, None);
                self.device.destroy_buffer(p.back, None);
                for m in p.memory { self.device.free_memory(m, None) }
            }
            self.picture = Some(self.picture(size).expect("a picture"));
        }
    }
    fn draw(&mut self) -> &mut dyn Draw { &mut self.shapes }
    fn pixels(&mut self, into: &mut Vec<u8>) {
        let (d, c, p) = (&self.device, self.work, self.picture.as_ref().expect("a size"));
        let ((w, h), shapes) = (p.size, self.shapes.bytes());
        // SAFETY: the card has finished the last frame, since each one is waited for. The copies fit, by MOST and by the size of the picture.
        unsafe {
            std::ptr::copy_nonoverlapping(shapes.as_ptr(), self.room.1, shapes.len());
            d.begin_command_buffer(c, &vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT)).unwrap();
            let all = vk::Rect2D { extent: vk::Extent2D { width: w, height: h }, ..Default::default() };
            let ground = [vk::ClearValue { color: vk::ClearColorValue { float32: self.shapes.ground } }];
            d.cmd_begin_render_pass(c, &vk::RenderPassBeginInfo::default().render_pass(self.pass).framebuffer(p.frame).render_area(all).clear_values(&ground), vk::SubpassContents::INLINE);
            d.cmd_bind_pipeline(c, vk::PipelineBindPoint::GRAPHICS, self.plan);
            d.cmd_set_viewport(c, 0, &[vk::Viewport { x: 0.0, y: 0.0, width: w as f32, height: h as f32, min_depth: 0.0, max_depth: 1.0 }]);
            d.cmd_set_scissor(c, 0, &[all]);
            let size: Vec<u8> = [w as f32, h as f32].iter().flat_map(|v| v.to_ne_bytes()).collect();
            d.cmd_push_constants(c, self.layout, vk::ShaderStageFlags::VERTEX, 0, &size);
            d.cmd_bind_vertex_buffers(c, 0, &[self.room.0], &[0]);
            d.cmd_draw(c, 4, self.shapes.all.len() as u32, 0, 0);
            d.cmd_end_render_pass(c);
            let part = vk::ImageSubresourceLayers { aspect_mask: vk::ImageAspectFlags::COLOR, layer_count: 1, ..Default::default() };
            d.cmd_copy_image_to_buffer(c, p.image, vk::ImageLayout::TRANSFER_SRC_OPTIMAL, p.back, &[vk::BufferImageCopy { image_subresource: part, image_extent: vk::Extent3D { width: w, height: h, depth: 1 }, ..Default::default() }]);
            let seen = [vk::MemoryBarrier::default().src_access_mask(vk::AccessFlags::TRANSFER_WRITE).dst_access_mask(vk::AccessFlags::HOST_READ)];
            d.cmd_pipeline_barrier(c, vk::PipelineStageFlags::TRANSFER, vk::PipelineStageFlags::HOST, Default::default(), &seen, &[], &[]);
            d.end_command_buffer(c).unwrap();
            d.queue_submit(self.queue, &[vk::SubmitInfo::default().command_buffers(&[c])], self.done).unwrap();
            d.wait_for_fences(&[self.done], true, u64::MAX).unwrap();
            d.reset_fences(&[self.done]).unwrap();
            into.clear();
            straight(std::slice::from_raw_parts(p.data, (w * h * 4) as usize), into);
        }
    }
}
