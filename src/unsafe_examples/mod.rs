//! Unsafe Rust Programming Examples
//! 
//! This module demonstrates:
//! - Raw pointers
//! - Unsafe functions and blocks
//! - FFI (Foreign Function Interface)
//! - Unsafe traits
//! - Interior mutability patterns

use std::marker::PhantomData;
use std::mem::{self, MaybeUninit};
use std::ptr::{self, NonNull};
use std::alloc::{self, Layout};

/// Custom vector implementation using unsafe Rust
/// 
/// This demonstrates raw pointer manipulation and memory management.
pub struct RawVec<T> {
    /// Pointer to the heap-allocated buffer
    ptr: NonNull<T>,
    /// Current capacity
    capacity: usize,
    /// PhantomData to mark ownership
    _marker: PhantomData<T>,
}

impl<T> RawVec<T> {
    /// Create a new empty RawVec
    pub fn new() -> Self {
        // Use a dangling pointer for empty vector
        let ptr = NonNull::dangling();
        
        Self {
            ptr,
            capacity: 0,
            _marker: PhantomData,
        }
    }
    
    /// Create with specific capacity
    pub fn with_capacity(capacity: usize) -> Self {
        if capacity == 0 {
            return Self::new();
        }
        
        // Allocate memory
        let layout = Layout::array::<T>(capacity).unwrap();
        
        // SAFETY: layout is non-zero size
        let ptr = unsafe { alloc::alloc(layout) as *mut T };
        
        if ptr.is_null() {
            alloc::handle_alloc_error(layout);
        }
        
        Self {
            ptr: unsafe { NonNull::new_unchecked(ptr) },
            capacity,
            _marker: PhantomData,
        }
    }
    
    /// Get pointer to the buffer
    pub fn as_ptr(&self) -> *mut T {
        self.ptr.as_ptr()
    }
    
    /// Get capacity
    pub fn capacity(&self) -> usize {
        self.capacity
    }
    
    /// Grow the buffer to new capacity
    /// 
    /// # Safety
    /// Caller must ensure that `new_cap` is greater than current capacity
    pub unsafe fn grow(&mut self, new_cap: usize) {
        debug_assert!(new_cap > self.capacity);
        
        let new_layout = Layout::array::<T>(new_cap).unwrap();
        
        let new_ptr = if self.capacity == 0 {
            // First allocation
            alloc::alloc(new_layout)
        } else {
            // Reallocate
            let old_layout = Layout::array::<T>(self.capacity).unwrap();
            alloc::realloc(self.ptr.as_ptr() as *mut u8, old_layout, new_layout.size())
        };
        
        if new_ptr.is_null() {
            alloc::handle_alloc_error(new_layout);
        }
        
        self.ptr = NonNull::new_unchecked(new_ptr as *mut T);
        self.capacity = new_cap;
    }
}

impl<T> Drop for RawVec<T> {
    fn drop(&mut self) {
        if self.capacity > 0 {
            let layout = Layout::array::<T>(self.capacity).unwrap();
            
            // SAFETY: ptr was allocated with this layout
            unsafe {
                alloc::dealloc(self.ptr.as_ptr() as *mut u8, layout);
            }
        }
    }
}

// SAFETY: RawVec owns the data and is Send if T is Send
unsafe impl<T: Send> Send for RawVec<T> {}

// SAFETY: RawVec owns the data and is Sync if T is Sync
unsafe impl<T: Sync> Sync for RawVec<T> {}

/// Unsafe singly-linked list
pub struct UnsafeList<T> {
    head: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<Box<Node<T>>>,
}

struct Node<T> {
    data: T,
    next: Option<NonNull<Node<T>>>,
}

impl<T> UnsafeList<T> {
    /// Create a new empty list
    pub fn new() -> Self {
        Self {
            head: None,
            len: 0,
            _marker: PhantomData,
        }
    }
    
    /// Push element to front of list
    pub fn push(&mut self, data: T) {
        // Allocate new node on heap
        let new_node = Box::new(Node {
            data,
            next: self.head,
        });
        
        // Convert to raw pointer
        let new_node_ptr = NonNull::new(Box::into_raw(new_node));
        
        self.head = new_node_ptr;
        self.len += 1;
    }
    
    /// Pop element from front of list
    pub fn pop(&mut self) -> Option<T> {
        self.head.map(|node| {
            // SAFETY: head is always valid when not None
            unsafe {
                let node = Box::from_raw(node.as_ptr());
                self.head = node.next;
                self.len -= 1;
                node.data
            }
        })
    }
    
    /// Get reference to first element
    pub fn peek(&self) -> Option<&T> {
        // SAFETY: head is always valid when not None
        unsafe { self.head.map(|node| &(*node.as_ptr()).data) }
    }
    
    /// Get mutable reference to first element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        // SAFETY: head is always valid when not None
        unsafe { self.head.map(|node| &mut (*node.as_ptr()).data) }
    }
    
    /// Get length
    pub fn len(&self) -> usize {
        self.len
    }
    
    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl<T> Drop for UnsafeList<T> {
    fn drop(&mut self) {
        // Pop all elements to free memory
        while self.pop().is_some() {}
    }
}

// SAFETY: List owns all nodes
unsafe impl<T: Send> Send for UnsafeList<T> {}
unsafe impl<T: Sync> Sync for UnsafeList<T> {}

/// Type-erased function pointer using unsafe
pub struct RawFn {
    /// Function pointer
    ptr: *const (),
    /// Call function (type-erased)
    caller: unsafe fn(*const (), *const ()) -> *const (),
}

impl RawFn {
    /// Create a new raw function pointer
    /// 
    /// # Safety
    /// Caller must ensure the function signature matches
    pub unsafe fn new<F, A, R>(f: F) -> Self
    where
        F: Fn(A) -> R,
    {
        Self {
            ptr: mem::transmute(Box::new(f)),
            caller: Self::call::<F, A, R>,
        }
    }
    
    /// Call the function
    /// 
    /// # Safety
    /// Caller must ensure correct argument and return types
    pub unsafe fn call<A, R>(&self, arg: A) -> R {
        let result = (self.caller)(self.ptr, mem::transmute(&arg));
        mem::transmute_copy(&result)
    }
    
    /// Internal call function
    unsafe fn call<F, A, R>(ptr: *const (), arg: *const ()) -> *const ()
    where
        F: Fn(A) -> R,
    {
        let f: &F = mem::transmute(ptr);
        let arg: &A = mem::transmute(arg);
        let result = f(*arg);
        mem::transmute(Box::new(result))
    }
}

/// Manual memory management example
pub struct ManualBuffer {
    /// Raw pointer to buffer
    ptr: *mut u8,
    /// Buffer size
    size: usize,
}

impl ManualBuffer {
    /// Allocate a new buffer
    pub fn new(size: usize) -> Self {
        if size == 0 {
            return Self {
                ptr: ptr::null_mut(),
                size: 0,
            };
        }
        
        let layout = Layout::from_size_align(size, 1).unwrap();
        
        // SAFETY: layout is valid
        let ptr = unsafe { alloc::alloc(layout) };
        
        if ptr.is_null() {
            alloc::handle_alloc_error(layout);
        }
        
        Self { ptr, size }
    }
    
    /// Get buffer as slice
    /// 
    /// # Safety
    /// Caller must ensure buffer is valid and not mutated elsewhere
    pub unsafe fn as_slice(&self) -> &[u8] {
        if self.ptr.is_null() {
            &[]
        } else {
            std::slice::from_raw_parts(self.ptr, self.size)
        }
    }
    
    /// Get buffer as mutable slice
    /// 
    /// # Safety
    /// Caller must ensure buffer is valid and exclusive access
    pub unsafe fn as_mut_slice(&mut self) -> &mut [u8] {
        if self.ptr.is_null() {
            &mut []
        } else {
            std::slice::from_raw_parts_mut(self.ptr, self.size)
        }
    }
    
    /// Write data to buffer
    /// 
    /// # Safety
    /// Caller must ensure offset + data.len() <= size
    pub unsafe fn write(&mut self, offset: usize, data: &[u8]) {
        debug_assert!(offset + data.len() <= self.size);
        
        ptr::copy_nonoverlapping(
            data.as_ptr(),
            self.ptr.add(offset),
            data.len(),
        );
    }
    
    /// Read data from buffer
    /// 
    /// # Safety
    /// Caller must ensure offset + len <= size
    pub unsafe fn read(&self, offset: usize, len: usize) -> Vec<u8> {
        debug_assert!(offset + len <= self.size);
        
        let mut result = Vec::with_capacity(len);
        ptr::copy_nonoverlapping(
            self.ptr.add(offset),
            result.as_mut_ptr(),
            len,
        );
        result.set_len(len);
        result
    }
    
    /// Zero the buffer
    pub fn zero(&mut self) {
        if !self.ptr.is_null() {
            // SAFETY: ptr is valid and size is correct
            unsafe {
                ptr::write_bytes(self.ptr, 0, self.size);
            }
        }
    }
    
    /// Get size
    pub fn size(&self) -> usize {
        self.size
    }
}

impl Drop for ManualBuffer {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            let layout = Layout::from_size_align(self.size, 1).unwrap();
            
            // SAFETY: ptr was allocated with this layout
            unsafe {
                alloc::dealloc(self.ptr, layout);
            }
        }
    }
}

/// Union for type punning (unsafe)
#[repr(C)]
pub union FloatInt {
    pub f: f32,
    pub i: u32,
}

impl FloatInt {
    /// Convert f32 to u32 bits
    pub fn from_f32(f: f32) -> u32 {
        // SAFETY: union access is safe for reading
        unsafe { Self { f }.i }
    }
    
    /// Convert u32 bits to f32
    pub fn to_f32(i: u32) -> f32 {
        // SAFETY: union access is safe for reading
        unsafe { Self { i }.f }
    }
}

/// Volatile memory access example
/// 
/// Used for memory-mapped I/O in embedded systems
pub struct MmioRegister {
    /// Memory-mapped address
    addr: *mut u32,
}

impl MmioRegister {
    /// Create new MMIO register at address
    /// 
    /// # Safety
    /// Caller must ensure addr is a valid memory-mapped register
    pub unsafe fn new(addr: usize) -> Self {
        Self {
            addr: addr as *mut u32,
        }
    }
    
    /// Read from register (volatile)
    /// 
    /// # Safety
    /// Caller must ensure register is valid
    pub unsafe fn read(&self) -> u32 {
        ptr::read_volatile(self.addr)
    }
    
    /// Write to register (volatile)
    /// 
    /// # Safety
    /// Caller must ensure register is valid
    pub unsafe fn write(&mut self, value: u32) {
        ptr::write_volatile(self.addr, value);
    }
    
    /// Set bits (read-modify-write)
    /// 
    /// # Safety
    /// Caller must ensure register is valid
    pub unsafe fn set_bits(&mut self, mask: u32) {
        let value = self.read();
        self.write(value | mask);
    }
    
    /// Clear bits (read-modify-write)
    /// 
    /// # Safety
    /// Caller must ensure register is valid
    pub unsafe fn clear_bits(&mut self, mask: u32) {
        let value = self.read();
        self.write(value & !mask);
    }
}

/// Unsafe trait for zero-cost abstractions
/// 
/// # Safety
/// Implementors must ensure the trait's safety invariants
pub unsafe trait ZeroCopy: Sized {
    /// Convert to bytes without copying
    /// 
    /// # Safety
    /// The returned slice must not outlive self
    unsafe fn as_bytes(&self) -> &[u8] {
        std::slice::from_raw_parts(
            self as *const _ as *const u8,
            mem::size_of::<Self>(),
        )
    }
    
    /// Convert from bytes without copying
    /// 
    /// # Safety
    /// The bytes must be a valid representation of Self
    unsafe fn from_bytes(bytes: &[u8]) -> &Self {
        debug_assert!(bytes.len() >= mem::size_of::<Self>());
        &*(bytes.as_ptr() as *const Self)
    }
}

// SAFETY: u32 has no invalid bit patterns
unsafe impl ZeroCopy for u32 {}

// SAFETY: i32 has no invalid bit patterns
unsafe impl ZeroCopy for i32 {}

// SAFETY: f32 has no invalid bit patterns (though some are NaN)
unsafe impl ZeroCopy for f32 {}

/// Custom DST (Dynamically Sized Type) example
pub struct CustomSlice<T> {
    /// Length of slice
    len: usize,
    /// Phantom data for T
    _marker: PhantomData<T>,
}

impl<T> CustomSlice<T> {
    /// Create from raw parts
    /// 
    /// # Safety
    /// Caller must ensure data is valid for len elements
    pub unsafe fn from_raw_parts(data: *const T, len: usize) -> *const Self {
        // This is a simplified example - real DSTs are more complex
        ptr::slice_from_raw_parts(data, len) as *const Self
    }
}

/// Unsafe cell for interior mutability (simplified)
pub struct UnsafeCell<T: ?Sized> {
    value: std::cell::UnsafeCell<T>,
}

impl<T> UnsafeCell<T> {
    /// Create new UnsafeCell
    pub fn new(value: T) -> Self {
        Self {
            value: std::cell::UnsafeCell::new(value),
        }
    }
    
    /// Get immutable reference
    pub fn get(&self) -> *const T {
        self.value.get()
    }
    
    /// Get mutable reference
    pub fn get_mut(&self) -> *mut T {
        self.value.get()
    }
    
    /// Get immutable reference (unsafe)
    /// 
    /// # Safety
    /// Caller must ensure no mutable references exist
    pub unsafe fn as_ref(&self) -> &T {
        &*self.value.get()
    }
    
    /// Get mutable reference (unsafe)
    /// 
    /// # Safety
    /// Caller must ensure exclusive access
    pub unsafe fn as_mut(&self) -> &mut T {
        &mut *self.value.get()
    }
}

// SAFETY: UnsafeCell provides interior mutability
unsafe impl<T: ?Sized + Send> Send for UnsafeCell<T> where T: Send {}
unsafe impl<T: ?Sized + Send> Sync for UnsafeCell<T> where T: Send {}

/// FFI example - C interface
pub mod ffi {
    use super::*;
    use std::os::raw::{c_char, c_int, c_void};
    
    /// C-compatible string
    #[repr(C)]
pub struct CString {
        ptr: *mut c_char,
        len: usize,
    }
    
    impl CString {
        /// Create from Rust string
        pub fn new(s: &str) -> Self {
            let bytes = s.as_bytes();
            let layout = Layout::array::<c_char>(bytes.len() + 1).unwrap();
            
            // SAFETY: layout is valid
            let ptr = unsafe { alloc::alloc(layout) as *mut c_char };
            
            if ptr.is_null() {
                alloc::handle_alloc_error(layout);
            }
            
            // SAFETY: ptr is valid and has enough space
            unsafe {
                ptr::copy_nonoverlapping(
                    bytes.as_ptr() as *const c_char,
                    ptr,
                    bytes.len(),
                );
                *ptr.add(bytes.len()) = 0; // Null terminator
            }
            
            Self {
                ptr,
                len: bytes.len(),
            }
        }
        
        /// Get raw pointer
        pub fn as_ptr(&self) -> *const c_char {
            self.ptr
        }
        
        /// Convert to Rust string (unsafe)
        /// 
        /// # Safety
        /// Caller must ensure pointer is valid and null-terminated
        pub unsafe fn from_ptr(ptr: *const c_char) -> Option<String> {
            if ptr.is_null() {
                return None;
            }
            
            let mut len = 0;
            while *ptr.add(len) != 0 {
                len += 1;
            }
            
            let slice = std::slice::from_raw_parts(ptr as *const u8, len);
            String::from_utf8(slice.to_vec()).ok()
        }
    }
    
    impl Drop for CString {
        fn drop(&mut self) {
            if !self.ptr.is_null() {
                let layout = Layout::array::<c_char>(self.len + 1).unwrap();
                
                // SAFETY: ptr was allocated with this layout
                unsafe {
                    alloc::dealloc(self.ptr as *mut u8, layout);
                }
            }
        }
    }
    
    /// C-compatible callback wrapper
    pub struct Callback {
        func: extern "C" fn(*const c_void),
        data: *const c_void,
    }
    
    impl Callback {
        /// Create new callback
        /// 
        /// # Safety
        /// Caller must ensure function pointer is valid
        pub unsafe fn new(
            func: extern "C" fn(*const c_void),
            data: *const c_void,
        ) -> Self {
            Self { func, data }
        }
        
        /// Call the callback
        /// 
        /// # Safety
        /// Caller must ensure callback is still valid
        pub unsafe fn call(&self) {
            (self.func)(self.data);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_raw_vec() {
        let mut vec = RawVec::<i32>::with_capacity(10);
        assert_eq!(vec.capacity(), 10);
        
        // SAFETY: we're writing within capacity
        unsafe {
            ptr::write(vec.as_ptr(), 42);
            assert_eq!(ptr::read(vec.as_ptr()), 42);
        }
    }

    #[test]
    fn test_unsafe_list() {
        let mut list = UnsafeList::new();
        
        list.push(1);
        list.push(2);
        list.push(3);
        
        assert_eq!(list.len(), 3);
        assert_eq!(list.pop(), Some(3));
        assert_eq!(list.pop(), Some(2));
        assert_eq!(list.pop(), Some(1));
        assert_eq!(list.pop(), None);
    }

    #[test]
    fn test_manual_buffer() {
        let mut buf = ManualBuffer::new(100);
        
        // SAFETY: we're writing within bounds
        unsafe {
            buf.write(0, b"Hello");
            let data = buf.read(0, 5);
            assert_eq!(&data, b"Hello");
        }
    }

    #[test]
    fn test_float_int_union() {
        let f: f32 = 3.14159;
        let bits = FloatInt::from_f32(f);
        let f2 = FloatInt::to_f32(bits);
        
        assert!((f - f2).abs() < 0.0001);
    }

    #[test]
    fn test_zero_copy() {
        let x: u32 = 0x12345678;
        
        // SAFETY: u32 implements ZeroCopy
        let bytes = unsafe { x.as_bytes() };
        assert_eq!(bytes.len(), 4);
        
        // SAFETY: bytes are valid u32 representation
        let y = unsafe { *u32::from_bytes(bytes) };
        assert_eq!(x, y);
    }

    #[test]
    fn test_ffi_cstring() {
        let cstr = ffi::CString::new("Hello, FFI!");
        assert!(!cstr.as_ptr().is_null());
        
        // SAFETY: pointer is valid and null-terminated
        unsafe {
            let s = ffi::CString::from_ptr(cstr.as_ptr()).unwrap();
            assert_eq!(s, "Hello, FFI!");
        }
    }
}
