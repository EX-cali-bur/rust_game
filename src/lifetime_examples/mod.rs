//! Lifetime Examples and Patterns
//! 
//! This module demonstrates Rust's lifetime system:
//! - Basic lifetime annotations
//! - Lifetime elision
//! - Lifetime bounds
//! - Higher-Ranked Trait Bounds (HRTB)

use std::fmt;

/// A URL parser that uses lifetimes to avoid allocations
/// 
/// This struct holds references to the original string rather than
/// creating new String allocations for each component.
#[derive(Debug, Clone, Copy)]
pub struct ParsedUrl<'a> {
    /// Protocol (e.g., "https")
    pub protocol: &'a str,
    /// Host (e.g., "example.com")
    pub host: &'a str,
    /// Path (e.g., "/path/to/resource")
    pub path: &'a str,
    /// Query string (e.g., "key=value")
    pub query: Option<&'a str>,
    /// Fragment (e.g., "section")
    pub fragment: Option<&'a str>,
}

impl<'a> ParsedUrl<'a> {
    /// Parse a URL string
    /// 
    /// The lifetime 'a ensures all references are valid as long as
    /// the input string is valid.
    pub fn parse(url: &'a str) -> Option<Self> {
        // Find protocol
        let protocol_end = url.find("://")?;
        let protocol = &url[..protocol_end];
        
        let rest = &url[protocol_end + 3..];
        
        // Find host and path
        let (host, rest) = if let Some(path_start) = rest.find('/') {
            (&rest[..path_start], &rest[path_start..])
        } else {
            (rest, "")
        };
        
        // Find path, query, and fragment
        let (path, query, fragment) = if let Some(query_start) = rest.find('?') {
            let path_part = &rest[..query_start];
            let query_part = &rest[query_start + 1..];
            
            if let Some(fragment_start) = query_part.find('#') {
                (path_part, 
                 Some(&query_part[..fragment_start]),
                 Some(&query_part[fragment_start + 1..]))
            } else {
                (path_part, Some(query_part), None)
            }
        } else if let Some(fragment_start) = rest.find('#') {
            (&rest[..fragment_start], None, Some(&rest[fragment_start + 1..]))
        } else {
            (rest, None, None)
        };
        
        Some(Self {
            protocol,
            host,
            path,
            query,
            fragment,
        })
    }
    
    /// Get full URL string
    pub fn to_url_string(&self) -> String {
        let mut result = format!("{}://{}{}", self.protocol, self.host, self.path);
        
        if let Some(query) = self.query {
            result.push('?');
            result.push_str(query);
        }
        
        if let Some(fragment) = self.fragment {
            result.push('#');
            result.push_str(fragment);
        }
        
        result
    }
}

impl<'a> fmt::Display for ParsedUrl<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}://{}{}", self.protocol, self.host, self.path)?;
        
        if let Some(query) = self.query {
            write!(f, "?{}", query)?;
        }
        
        if let Some(fragment) = self.fragment {
            write!(f, "#{}", fragment)?;
        }
        
        Ok(())
    }
}

/// A buffer with lifetime annotations
pub struct Buffer<'a> {
    data: &'a [u8],
    position: usize,
}

impl<'a> Buffer<'a> {
    /// Create a new buffer from a byte slice
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, position: 0 }
    }
    
    /// Read bytes from the buffer
    pub fn read(&mut self, len: usize) -> Option<&'a [u8]> {
        if self.position + len > self.data.len() {
            return None;
        }
        
        let result = &self.data[self.position..self.position + len];
        self.position += len;
        Some(result)
    }
    
    /// Read until a delimiter
    pub fn read_until(&mut self, delimiter: u8) -> Option<&'a [u8]> {
        let start = self.position;
        
        while self.position < self.data.len() {
            if self.data[self.position] == delimiter {
                let result = &self.data[start..self.position];
                self.position += 1; // Skip delimiter
                return Some(result);
            }
            self.position += 1;
        }
        
        None
    }
    
    /// Get remaining data
    pub fn remaining(&self) -> &'a [u8] {
        &self.data[self.position..]
    }
    
    /// Check if buffer is empty
    pub fn is_empty(&self) -> bool {
        self.position >= self.data.len()
    }
    
    /// Reset position
    pub fn reset(&mut self) {
        self.position = 0;
    }
}

/// A generic parser that works with any input type
/// 
/// The lifetime 'a is bound to the input type I.
pub struct Parser<'a, I: ?Sized> {
    input: &'a I,
}

impl<'a, I: ?Sized> Parser<'a, I> {
    /// Create a new parser
    pub fn new(input: &'a I) -> Self {
        Self { input }
    }
    
    /// Get the input reference
    pub fn input(&self) -> &'a I {
        self.input
    }
}

/// Trait for types that can be parsed
/// 
/// The lifetime 'a ensures the parsed result doesn't outlive the input.
pub trait Parsable<'a>: Sized {
    /// Parse from input
    fn parse(input: &'a str) -> Option<Self>;
}

/// Example: Parse a coordinate pair
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coordinate {
    pub x: f64,
    pub y: f64,
}

impl<'a> Parsable<'a> for Coordinate {
    fn parse(input: &'a str) -> Option<Self> {
        let parts: Vec<&str> = input.split(',').collect();
        if parts.len() != 2 {
            return None;
        }
        
        let x = parts[0].trim().parse().ok()?;
        let y = parts[1].trim().parse().ok()?;
        
        Some(Self { x, y })
    }
}

/// Function with explicit lifetime annotations
/// 
/// Returns the longer of two string slices.
/// Both input lifetimes are tied to 'a, and the output
/// lifetime is also 'a.
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() {
        a
    } else {
        b
    }
}

/// Function with multiple lifetimes
/// 
/// This function has two input lifetimes and one output lifetime.
/// The output lifetime is tied to the first input.
pub fn extract_prefix<'a, 'b>(
    full: &'a str,
    prefix_len: usize,
    _other: &'b str,
) -> &'a str {
    &full[..prefix_len.min(full.len())]
}

/// A struct with a lifetime parameter that holds a reference
pub struct RefHolder<'a, T: ?Sized> {
    reference: &'a T,
}

impl<'a, T: ?Sized> RefHolder<'a, T> {
    /// Create a new RefHolder
    pub fn new(reference: &'a T) -> Self {
        Self { reference }
    }
    
    /// Get the reference
    pub fn get(&self) -> &'a T {
        self.reference
    }
}

/// A struct with multiple lifetime parameters
pub struct DoubleRef<'a, 'b, T: ?Sized, U: ?Sized> {
    first: &'a T,
    second: &'b U,
}

impl<'a, 'b, T: ?Sized, U: ?Sized> DoubleRef<'a, 'b, T, U> {
    /// Create a new DoubleRef
    pub fn new(first: &'a T, second: &'b U) -> Self {
        Self { first, second }
    }
    
    /// Get the first reference
    pub fn first(&self) -> &'a T {
        self.first
    }
    
    /// Get the second reference
    pub fn second(&self) -> &'b U {
        self.second
    }
}

/// Higher-Ranked Trait Bound (HRTB) example
/// 
/// This function can accept any closure that works with any lifetime.
pub fn with_string<F>(f: F)
where
    F: for<'a> Fn(&'a str) -> &'a str,
{
    let s = "hello world";
    let result = f(s);
    println!("Result: {}", result);
}

/// Static lifetime example
/// 
/// Static data lives for the entire program duration.
pub fn get_static_string() -> &'static str {
    "This is a static string that lives for the entire program"
}

/// Configuration with borrowed strings
/// 
/// This struct uses lifetimes to avoid allocations when
/// the configuration strings are already available.
#[derive(Debug, Clone, Copy)]
pub struct Config<'a> {
    /// Server host
    pub host: &'a str,
    /// Server port
    pub port: u16,
    /// Database URL
    pub database_url: &'a str,
    /// Log level
    pub log_level: &'a str,
}

impl<'a> Config<'a> {
    /// Create a new configuration
    pub fn new(
        host: &'a str,
        port: u16,
        database_url: &'a str,
        log_level: &'a str,
    ) -> Self {
        Self {
            host,
            port,
            database_url,
            log_level,
        }
    }
    
    /// Get full address
    pub fn address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

/// A tokenizer that returns string slices
pub struct Tokenizer<'a> {
    input: &'a str,
    delimiters: &'a [char],
}

impl<'a> Tokenizer<'a> {
    /// Create a new tokenizer
    pub fn new(input: &'a str, delimiters: &'a [char]) -> Self {
        Self { input, delimiters }
    }
    
    /// Get next token
    pub fn next_token(&mut self) -> Option<&'a str> {
        // Skip leading delimiters
        let start = self.input
            .find(|c: char| !self.delimiters.contains(&c))
            .unwrap_or(self.input.len());
        
        self.input = &self.input[start..];
        
        if self.input.is_empty() {
            return None;
        }
        
        // Find end of token
        let end = self.input
            .find(|c: char| self.delimiters.contains(&c))
            .unwrap_or(self.input.len());
        
        let token = &self.input[..end];
        self.input = &self.input[end..];
        
        Some(token)
    }
}

impl<'a> Iterator for Tokenizer<'a> {
    type Item = &'a str;
    
    fn next(&mut self) -> Option<Self::Item> {
        self.next_token()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parsed_url() {
        let url = "https://example.com/path?key=value#section";
        let parsed = ParsedUrl::parse(url).unwrap();
        
        assert_eq!(parsed.protocol, "https");
        assert_eq!(parsed.host, "example.com");
        assert_eq!(parsed.path, "/path");
        assert_eq!(parsed.query, Some("key=value"));
        assert_eq!(parsed.fragment, Some("section"));
    }

    #[test]
    fn test_buffer() {
        let data = b"Hello,World,Test";
        let mut buffer = Buffer::new(data);
        
        let token = buffer.read_until(b',').unwrap();
        assert_eq!(token, b"Hello");
        
        let token = buffer.read_until(b',').unwrap();
        assert_eq!(token, b"World");
    }

    #[test]
    fn test_longest() {
        let a = "short";
        let b = "longer string";
        
        assert_eq!(longest(a, b), b);
        assert_eq!(longest(b, a), b);
    }

    #[test]
    fn test_coordinate_parse() {
        let coord = Coordinate::parse("10.5, 20.3").unwrap();
        assert_eq!(coord.x, 10.5);
        assert_eq!(coord.y, 20.3);
    }

    #[test]
    fn test_tokenizer() {
        let input = "apple, banana, cherry";
        let delimiters = &[',', ' '];
        let tokenizer = Tokenizer::new(input, delimiters);
        
        let tokens: Vec<&str> = tokenizer.collect();
        assert_eq!(tokens, vec!["apple", "banana", "cherry"]);
    }

    #[test]
    fn test_config() {
        let config = Config::new("localhost", 8080, "postgres://db", "info");
        assert_eq!(config.address(), "localhost:8080");
    }
}
