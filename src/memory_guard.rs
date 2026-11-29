use vulkanalia::vk;

pub struct MappedMemory<'a> {
    allocator: &'a vulkanalia_vma::Allocator,
    allocation: vulkanalia_vma::Allocation,
    ptr: *mut u8,
}

impl<'a> MappedMemory<'a> {
    pub fn new(allocator: &'a vulkanalia_vma::Allocator, allocation: vulkanalia_vma::Allocation) -> Self {
        let ptr = unsafe { allocator.map_memory(allocation) }.expect("Failed to map buffer memory");
        assert!(!ptr.is_null());
        Self {
            allocator,
            allocation,
            ptr,
        }
    }

    pub fn write<T: Copy>(&mut self, data: &[T]) {
        let allocation_size = usize::try_from(self.allocator.get_allocation_info(self.allocation).size)
            .expect("Allocation size does not fit usize");

        let write_size = size_of_val(data);

        assert!(
            write_size <= allocation_size,
            "Mapped write of {write_size} bytes exceeds allocation size of {allocation_size} bytes"
        );

        assert_eq!(
            (self.ptr as usize) % std::mem::align_of::<T>(),
            0,
            "Mapped pointer is not aligned for {}",
            std::any::type_name::<T>()
        );

        unsafe {
            std::ptr::copy_nonoverlapping(data.as_ptr(), self.ptr.cast::<T>(), data.len());
        }
    }
}

impl Drop for MappedMemory<'_> {
    fn drop(&mut self) {
        unsafe {
            self.allocator
                .flush_allocation(self.allocation, 0, vk::WHOLE_SIZE)
                .expect("Failed to flush mapped memory");

            self.allocator.unmap_memory(self.allocation);
        }
    }
}
