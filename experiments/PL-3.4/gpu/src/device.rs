use std::time::Duration;
use wgpu::{Buffer, BufferUsages as Usage, ComputePipeline, Device, Queue};

pub struct Prober {
    device: Device,
    queue: Queue,
    pipeline: ComputePipeline,
    pub info: wgpu::AdapterInfo,
}

impl Prober {
    pub async fn new(metal: bool) -> Self {
        let backends = if metal {
            wgpu::Backends::METAL
        } else {
            wgpu::Backends::VULKAN
        };
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends,
            ..Default::default()
        });
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                force_fallback_adapter: !metal,
                ..Default::default()
            })
            .await
            .expect("required adapter unavailable");
        let info = adapter.get_info();
        if metal {
            assert_eq!(info.backend, wgpu::Backend::Metal);
            assert!(matches!(
                info.device_type,
                wgpu::DeviceType::IntegratedGpu | wgpu::DeviceType::DiscreteGpu
            ));
            assert!(info.name.starts_with("Apple "));
        } else {
            assert_eq!(info.backend, wgpu::Backend::Vulkan);
            assert_eq!(info.device_type, wgpu::DeviceType::Cpu);
        }
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default(), None)
            .await
            .expect("device request failed");
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Nat probes"),
            source: wgpu::ShaderSource::Wgsl(include_str!("probes.wgsl").into()),
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: None,
            layout: None,
            module: &shader,
            entry_point: "probes",
        });
        Self {
            device,
            queue,
            pipeline,
            info,
        }
    }

    pub fn prepare(&self, count: usize) -> Batch<'_> {
        assert!((1..=262_144).contains(&count));
        let size = count as u64 * 4;
        let buffer = |size, usage| {
            self.device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size,
                usage,
                mapped_at_creation: false,
            })
        };
        let input = buffer(size * 8, Usage::STORAGE | Usage::COPY_DST);
        let output = buffer(size, Usage::STORAGE | Usage::COPY_SRC | Usage::COPY_DST);
        let staging = buffer(size, Usage::COPY_DST | Usage::MAP_READ);
        let bindings = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: input.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: output.as_entire_binding(),
                },
            ],
        });
        Batch {
            gpu: self,
            input,
            output,
            staging,
            bindings,
            poison: vec![255; count * 4],
        }
    }
}

pub struct Batch<'a> {
    gpu: &'a Prober,
    input: Buffer,
    output: Buffer,
    staging: Buffer,
    bindings: wgpu::BindGroup,
    poison: Vec<u8>,
}

impl Batch<'_> {
    pub fn run(&self, packed: &[u8]) -> Vec<u32> {
        let size = self.output.size();
        assert_eq!(packed.len() as u64, size * 8);
        let gpu = self.gpu;
        gpu.queue.write_buffer(&self.input, 0, packed);
        gpu.queue.write_buffer(&self.output, 0, &self.poison);
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&gpu.pipeline);
            pass.set_bind_group(0, &self.bindings, &[]);
            pass.dispatch_workgroups((size as u32 / 4).div_ceil(64), 1, 1);
        }
        encoder.copy_buffer_to_buffer(&self.output, 0, &self.staging, 0, size);
        gpu.queue.submit([encoder.finish()]);
        let slice = self.staging.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |status| {
            let _ = tx.send(status);
        });
        gpu.device.poll(wgpu::Maintain::Wait);
        rx.recv_timeout(Duration::from_secs(10)).unwrap().unwrap();
        let values = slice
            .get_mapped_range()
            .chunks_exact(4)
            .map(|bytes| u32::from_le_bytes(bytes.try_into().unwrap()))
            .collect();
        self.staging.unmap();
        values
    }
}
