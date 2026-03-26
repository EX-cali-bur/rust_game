//! YOLOv8 Image Recognition Module
//! 
//! This module demonstrates:
//! - Image processing with Candle ML framework
//! - Object detection
//! - Image classification
//! - Integration with game objects

use candle_core::{Device, Tensor, DType};
use candle_nn::Module;
use image::{DynamicImage, GenericImageView, RgbImage};
use std::collections::HashMap;
use serde::{Deserialize, Serialize};

use crate::common::Position2D;
use crate::error_system::{GameError, GameResult};

/// Detected object information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedObject {
    /// Object class name
    pub class: String,
    /// Confidence score (0-1)
    pub confidence: f32,
    /// Bounding box (x, y, width, height)
    pub bbox: BoundingBox,
    /// Center position
    pub center: Position2D,
}

/// Bounding box
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct BoundingBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl BoundingBox {
    /// Create a new bounding box
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }
    
    /// Calculate area
    pub fn area(&self) -> f32 {
        self.width * self.height
    }
    
    /// Check if point is inside box
    pub fn contains(&self, point: &Position2D) -> bool {
        point.x >= self.x
            && point.x <= self.x + self.width
            && point.y >= self.y
            && point.y <= self.y + self.height
    }
    
    /// Calculate intersection with another box
    pub fn intersection(&self, other: &BoundingBox) -> f32 {
        let x1 = self.x.max(other.x);
        let y1 = self.y.max(other.y);
        let x2 = (self.x + self.width).min(other.x + other.width);
        let y2 = (self.y + self.height).min(other.y + other.height);
        
        if x2 < x1 || y2 < y1 {
            return 0.0;
        }
        
        (x2 - x1) * (y2 - y1)
    }
    
    /// Calculate IoU (Intersection over Union)
    pub fn iou(&self, other: &BoundingBox) -> f32 {
        let intersection = self.intersection(other);
        let union = self.area() + other.area() - intersection;
        
        if union == 0.0 {
            0.0
        } else {
            intersection / union
        }
    }
}

/// YOLO model configuration
#[derive(Debug, Clone)]
pub struct YoloConfig {
    /// Input image size
    pub input_size: (usize, usize),
    /// Confidence threshold
    pub conf_threshold: f32,
    /// NMS IoU threshold
    pub nms_threshold: f32,
    /// Number of classes
    pub num_classes: usize,
}

impl Default for YoloConfig {
    fn default() -> Self {
        Self {
            input_size: (640, 640),
            conf_threshold: 0.5,
            nms_threshold: 0.45,
            num_classes: 80, // COCO classes
        }
    }
}

/// Class names for COCO dataset
pub const COCO_CLASSES: &[&str] = &[
    "person", "bicycle", "car", "motorcycle", "airplane", "bus", "train", "truck", "boat",
    "traffic light", "fire hydrant", "stop sign", "parking meter", "bench", "bird", "cat",
    "dog", "horse", "sheep", "cow", "elephant", "bear", "zebra", "giraffe", "backpack",
    "umbrella", "handbag", "tie", "suitcase", "frisbee", "skis", "snowboard", "sports ball",
    "kite", "baseball bat", "baseball glove", "skateboard", "surfboard", "tennis racket",
    "bottle", "wine glass", "cup", "fork", "knife", "spoon", "bowl", "banana", "apple",
    "sandwich", "orange", "broccoli", "carrot", "hot dog", "pizza", "donut", "cake", "chair",
    "couch", "potted plant", "bed", "dining table", "toilet", "tv", "laptop", "mouse",
    "remote", "keyboard", "cell phone", "microwave", "oven", "toaster", "sink", "refrigerator",
    "book", "clock", "vase", "scissors", "teddy bear", "hair drier", "toothbrush",
];

/// YOLO detector
pub struct YoloDetector {
    config: YoloConfig,
    device: Device,
    class_names: Vec<String>,
}

impl YoloDetector {
    /// Create a new YOLO detector
    pub fn new(config: YoloConfig) -> GameResult<Self> {
        let device = Device::cuda_if_available(0)
            .unwrap_or_else(|_| Device::Cpu);
        
        let class_names = COCO_CLASSES
            .iter()
            .map(|&s| s.to_string())
            .collect();
        
        Ok(Self {
            config,
            device,
            class_names,
        })
    }
    
    /// Preprocess image for YOLO
    fn preprocess(&self, image: &DynamicImage) -> GameResult<Tensor> {
        let (target_w, target_h) = self.config.input_size;
        
        // Resize image
        let resized = image.resize_exact(
            target_w as u32,
            target_h as u32,
            image::imageops::FilterType::Lanczos3,
        );
        
        // Convert to RGB
        let rgb_image = resized.to_rgb8();
        
        // Normalize and convert to tensor
        let pixels: Vec<f32> = rgb_image
            .pixels()
            .flat_map(|p| {
                vec![
                    p[0] as f32 / 255.0,
                    p[1] as f32 / 255.0,
                    p[2] as f32 / 255.0,
                ]
            })
            .collect();
        
        let tensor = Tensor::from_vec(
            pixels,
            (target_h, target_w, 3),
            &self.device,
        ).map_err(|e| GameError::MachineLearning(e.to_string()))?;
        
        // Change shape from (H, W, C) to (1, C, H, W)
        let tensor = tensor
            .permute((2, 0, 1))
            .map_err(|e| GameError::MachineLearning(e.to_string()))?;
        
        let tensor = tensor
            .unsqueeze(0)
            .map_err(|e| GameError::MachineLearning(e.to_string()))?;
        
        Ok(tensor)
    }
    
    /// Detect objects in image
    pub fn detect(&self, image: &DynamicImage) -> GameResult<Vec<DetectedObject>> {
        // Preprocess
        let _input = self.preprocess(image)?;
        
        // In a real implementation, this would run the YOLO model
        // For demonstration, we return mock detections
        let detections = self.mock_detect(image);
        
        // Apply NMS
        let filtered = self.apply_nms(detections);
        
        Ok(filtered)
    }
    
    /// Mock detection for demonstration
    fn mock_detect(&self, image: &DynamicImage) -> Vec<DetectedObject> {
        let (width, height) = image.dimensions();
        let w = width as f32;
        let h = height as f32;
        
        vec![
            DetectedObject {
                class: "person".to_string(),
                confidence: 0.92,
                bbox: BoundingBox::new(w * 0.3, h * 0.2, w * 0.2, h * 0.5),
                center: Position2D::new(w * 0.4, h * 0.45),
            },
            DetectedObject {
                class: "car".to_string(),
                confidence: 0.87,
                bbox: BoundingBox::new(w * 0.6, h * 0.4, w * 0.25, h * 0.2),
                center: Position2D::new(w * 0.725, h * 0.5),
            },
            DetectedObject {
                class: "dog".to_string(),
                confidence: 0.78,
                bbox: BoundingBox::new(w * 0.1, h * 0.6, w * 0.15, h * 0.2),
                center: Position2D::new(w * 0.175, h * 0.7),
            },
        ]
    }
    
    /// Apply Non-Maximum Suppression
    fn apply_nms(&self, mut detections: Vec<DetectedObject>) -> Vec<DetectedObject> {
        // Sort by confidence (descending)
        detections.sort_by(|a, b| {
            b.confidence.partial_cmp(&a.confidence).unwrap()
        });
        
        let mut keep = Vec::new();
        let mut suppressed = vec![false; detections.len()];
        
        for i in 0..detections.len() {
            if suppressed[i] {
                continue;
            }
            
            keep.push(detections[i].clone());
            
            for j in (i + 1)..detections.len() {
                if suppressed[j] {
                    continue;
                }
                
                if detections[i].class == detections[j].class {
                    let iou = detections[i].bbox.iou(&detections[j].bbox);
                    if iou > self.config.nms_threshold {
                        suppressed[j] = true;
                    }
                }
            }
        }
        
        keep
    }
    
    /// Filter detections by class
    pub fn filter_by_class(&self, detections: &[DetectedObject], class: &str) -> Vec<DetectedObject> {
        detections
            .iter()
            .filter(|d| d.class == class)
            .cloned()
            .collect()
    }
    
    /// Filter detections by confidence
    pub fn filter_by_confidence(&self, detections: &[DetectedObject], threshold: f32) -> Vec<DetectedObject> {
        detections
            .iter()
            .filter(|d| d.confidence >= threshold)
            .cloned()
            .collect()
    }
    
    /// Get class name by index
    pub fn get_class_name(&self, index: usize) -> Option<&str> {
        self.class_names.get(index).map(|s| s.as_str())
    }
}

/// Image processor for game integration
pub struct GameImageProcessor {
    detector: YoloDetector,
    object_map: HashMap<String, String>, // Maps detected classes to game object types
}

impl GameImageProcessor {
    /// Create a new game image processor
    pub fn new(detector: YoloDetector) -> Self {
        let mut object_map = HashMap::new();
        
        // Map detected objects to game objects
        object_map.insert("person".to_string(), "player".to_string());
        object_map.insert("car".to_string(), "vehicle".to_string());
        object_map.insert("dog".to_string(), "npc".to_string());
        object_map.insert("cat".to_string(), "npc".to_string());
        object_map.insert("bird".to_string(), "flying_npc".to_string());
        
        Self {
            detector,
            object_map,
        }
    }
    
    /// Process image and convert to game objects
    pub fn process_for_game(&self, image: &DynamicImage) -> GameResult<Vec<GameObjectDetection>> {
        let detections = self.detector.detect(image)?;
        
        let game_objects: Vec<GameObjectDetection> = detections
            .into_iter()
            .filter_map(|det| {
                self.object_map.get(&det.class).map(|game_type| {
                    GameObjectDetection {
                        object_type: game_type.clone(),
                        position: det.center,
                        confidence: det.confidence,
                        bbox: det.bbox,
                        metadata: serde_json::json!({
                            "detected_class": det.class,
                        }),
                    }
                })
            })
            .collect();
        
        Ok(game_objects)
    }
    
    /// Add custom object mapping
    pub fn add_mapping(&mut self, detected_class: impl Into<String>, game_type: impl Into<String>) {
        self.object_map.insert(detected_class.into(), game_type.into());
    }
}

/// Game object detection result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameObjectDetection {
    /// Game object type
    pub object_type: String,
    /// Position in game world
    pub position: Position2D,
    /// Detection confidence
    pub confidence: f32,
    /// Bounding box
    pub bbox: BoundingBox,
    /// Additional metadata
    pub metadata: serde_json::Value,
}

/// Real-time object tracker
pub struct ObjectTracker {
    tracked_objects: HashMap<u64, TrackedObject>,
    next_id: u64,
}

/// Tracked object
#[derive(Debug, Clone)]
pub struct TrackedObject {
    pub id: u64,
    pub class: String,
    pub position: Position2D,
    pub bbox: BoundingBox,
    pub last_seen: i64,
    pub confidence_history: Vec<f32>,
}

impl ObjectTracker {
    /// Create a new object tracker
    pub fn new() -> Self {
        Self {
            tracked_objects: HashMap::new(),
            next_id: 1,
        }
    }
    
    /// Update tracker with new detections
    pub fn update(&mut self, detections: &[DetectedObject]) {
        let now = chrono::Utc::now().timestamp();
        
        for det in detections {
            // Try to match with existing tracked objects
            let mut matched = false;
            
            for tracked in self.tracked_objects.values_mut() {
                if tracked.class == det.class && tracked.bbox.iou(&det.bbox) > 0.5 {
                    // Update existing object
                    tracked.position = det.center;
                    tracked.bbox = det.bbox;
                    tracked.last_seen = now;
                    tracked.confidence_history.push(det.confidence);
                    
                    // Keep only last 10 confidence values
                    if tracked.confidence_history.len() > 10 {
                        tracked.confidence_history.remove(0);
                    }
                    
                    matched = true;
                    break;
                }
            }
            
            if !matched {
                // Create new tracked object
                let id = self.next_id;
                self.next_id += 1;
                
                self.tracked_objects.insert(id, TrackedObject {
                    id,
                    class: det.class.clone(),
                    position: det.center,
                    bbox: det.bbox,
                    last_seen: now,
                    confidence_history: vec![det.confidence],
                });
            }
        }
        
        // Remove old objects (not seen for 5 seconds)
        self.tracked_objects.retain(|_, obj| {
            now - obj.last_seen < 5
        });
    }
    
    /// Get all tracked objects
    pub fn get_tracked(&self) -> &HashMap<u64, TrackedObject> {
        &self.tracked_objects
    }
    
    /// Get tracked object by ID
    pub fn get_object(&self, id: u64) -> Option<&TrackedObject> {
        self.tracked_objects.get(&id)
    }
    
    /// Get average confidence for an object
    pub fn get_average_confidence(&self, id: u64) -> Option<f32> {
        self.tracked_objects.get(&id).map(|obj| {
            let sum: f32 = obj.confidence_history.iter().sum();
            sum / obj.confidence_history.len() as f32
        })
    }
}

impl Default for ObjectTracker {
    fn default() -> Self {
        Self::new()
    }
}

/// Utility functions for image processing

/// Load image from file
pub fn load_image(path: &str) -> GameResult<DynamicImage> {
    image::open(path)
        .map_err(|e| GameError::ImageProcessing(e.to_string()))
}

/// Save image to file
pub fn save_image(image: &DynamicImage, path: &str) -> GameResult<()> {
    image
        .save(path)
        .map_err(|e| GameError::ImageProcessing(e.to_string()))
}

/// Draw bounding box on image
pub fn draw_bbox(image: &mut RgbImage, bbox: &BoundingBox, color: [u8; 3]) {
    let x1 = bbox.x as u32;
    let y1 = bbox.y as u32;
    let x2 = (bbox.x + bbox.width) as u32;
    let y2 = (bbox.y + bbox.height) as u32;
    
    // Draw rectangle
    for x in x1..=x2 {
        if x < image.width() {
            if y1 < image.height() {
                image.put_pixel(x, y1, image::Rgb(color));
            }
            if y2 < image.height() {
                image.put_pixel(x, y2, image::Rgb(color));
            }
        }
    }
    
    for y in y1..=y2 {
        if y < image.height() {
            if x1 < image.width() {
                image.put_pixel(x1, y, image::Rgb(color));
            }
            if x2 < image.width() {
                image.put_pixel(x2, y, image::Rgb(color));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bounding_box() {
        let bbox1 = BoundingBox::new(0.0, 0.0, 10.0, 10.0);
        let bbox2 = BoundingBox::new(5.0, 5.0, 10.0, 10.0);
        
        assert!(bbox1.iou(&bbox2) > 0.0);
        assert!(bbox1.iou(&bbox2) < 1.0);
        
        let point = Position2D::new(5.0, 5.0);
        assert!(bbox1.contains(&point));
    }

    #[test]
    fn test_nms() {
        let detector = YoloDetector::new(YoloConfig::default()).unwrap();
        
        let detections = vec![
            DetectedObject {
                class: "person".to_string(),
                confidence: 0.9,
                bbox: BoundingBox::new(0.0, 0.0, 10.0, 10.0),
                center: Position2D::new(5.0, 5.0),
            },
            DetectedObject {
                class: "person".to_string(),
                confidence: 0.8,
                bbox: BoundingBox::new(1.0, 1.0, 10.0, 10.0),
                center: Position2D::new(6.0, 6.0),
            },
        ];
        
        let filtered = detector.apply_nms(detections);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].confidence, 0.9);
    }

    #[test]
    fn test_object_tracker() {
        let mut tracker = ObjectTracker::new();
        
        let detections = vec![
            DetectedObject {
                class: "person".to_string(),
                confidence: 0.9,
                bbox: BoundingBox::new(0.0, 0.0, 10.0, 10.0),
                center: Position2D::new(5.0, 5.0),
            },
        ];
        
        tracker.update(&detections);
        assert_eq!(tracker.get_tracked().len(), 1);
    }
}
