use crate::listener::{CursorAction, Listener};
use egui::Vec2;
use walkers::{Position, Projector};

/// Tipos de imágenes
///
/// # Campos
///
/// - `Airport`: Aeropuerto
/// - `_Airplane`: Avión
pub enum ImageType {
    Airport,
    _Airplane,
}

/// Estructura para almacenar los datos de las imágenes
///
/// # Campos
///
/// - `scale`: Escala de la imagen
/// - `size`: Tamaño de la imagen
/// - `rect`: Rectángulo de la imagen (para capturar eventos)
#[derive(Clone)]
pub struct ImageData {
    scale: Vec2,
    size: Vec2,
    rect: Option<egui::Rect>,
}

/// Tamaño en pixeles de la imagen de un aeropuerto
const AIRPORT_SIZE: Vec2 = Vec2::new(318.0, 400.0);
/// Escala de la imagen de un aeropuerto
const AIRPORT_SCALE: Vec2 = Vec2::splat(0.07);
/// Tamaño en pixeles de la imagen de un avión
const AIRPLANE_SIZE: Vec2 = Vec2::new(819.0, 760.0);
/// Escala de la imagen de un avión
const AIRPLANE_SCALE: Vec2 = Vec2::splat(0.03);

impl ImageData {
    /// Crea una nueva imagen
    pub fn new(image_type: ImageType) -> Self {
        let (scale, size) = match image_type {
            ImageType::Airport => (AIRPORT_SCALE, AIRPORT_SIZE),
            ImageType::_Airplane => (AIRPLANE_SCALE, AIRPLANE_SIZE),
        };
        ImageData {
            scale,
            size,
            rect: None,
        }
    }

    /// Devuelve la escala de la imagen
    pub fn get_scale(&self) -> (f32, f32) {
        self.scale.into()
    }

    /// Devuelve `true` si el cursor se encuentra posicionado sobre la imagen
    /// y se realiza la acción especificada
    pub fn is_interacting(&self, cursor_action: &CursorAction, listener: &Listener) -> bool {
        if let (Some(pos), Some(action)) = (listener.cursor_pos(), listener.cursor_action()) {
            self.rect
                .map_or(false, |rect| rect.contains(pos) && action == cursor_action)
        } else {
            false
        }
    }
}

// Setters
impl ImageData {
    /// Establece el rectángulo de la imagen, a partir de la posición y el proyector
    pub fn rect(&mut self, position: Position, projector: &Projector) {
        self.rect = Some(egui::Rect::from_center_size(
            projector.project(position).to_pos2(),
            self.size * self.scale,
        ));
    }
}
