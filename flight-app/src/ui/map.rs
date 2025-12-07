use crate::ui::textures::MapTextures;
use std::error::Error;
use walkers::{sources, HttpTiles, MapMemory, Position, Projector};

const DEFAULT_ZOOM: f32 = 4.0;
const CENTERED_ZOOM: f32 = 4.0;
const DEFAULT_POSITION: (f64, f64) = (-58.368662, -34.617672);

/// Estado del mapa
///
/// # Campos
///
/// - `tiles`: Capa de tiles del mapa (el mapa se divide en cuadros)
/// - `memory`: Memoria del mapa (posición y zoom)
/// - `textures`: Texturas usadas en el mapa
/// - `my_position`: Posición del usuario
/// - `projector`: Proyector de coordenadas, usado para convertir coordenadas a posiciones en pantalla
pub struct MapState {
    pub(crate) tiles: HttpTiles,
    pub(crate) memory: MapMemory,
    pub(crate) textures: MapTextures,
    pub(crate) my_position: Position,
    pub(crate) projector: Option<Projector>,
}

impl MapState {
    /// Crea un nuevo estado del mapa. Recibe un [`eframe::CreationContext`]
    ///
    /// Devuelve un [`Result`] con el estado del mapa o un error, si lo hubo
    ///
    /// Inicializa el mapa con la posición y zoom por defecto
    pub fn new(cc: &eframe::CreationContext) -> Result<Self, Box<dyn Error>> {
        let mut map_memory = MapMemory::default();
        let _ = map_memory.set_zoom(DEFAULT_ZOOM);

        Ok(Self {
            tiles: HttpTiles::new(sources::OpenStreetMap, cc.egui_ctx.to_owned()),
            memory: map_memory,
            textures: MapTextures::new(&cc.egui_ctx)?,
            my_position: Position::from_lon_lat(DEFAULT_POSITION.0, DEFAULT_POSITION.1),
            projector: None,
        })
    }

    /// Actualiza el proyector del mapa
    ///
    /// Recibe un [`egui::Rect`] y actualiza el proyector con la memoria y la posición del usuario
    pub fn update_projector(&mut self, rect: egui::Rect) {
        self.projector = Some(Projector::new(rect, &self.memory, self.my_position));
    }

    /// Hace zoom `CENTERED_ZOOM` en la posición `position`
    pub fn zoom_in(&mut self, position: Position) {
        self.memory.center_at(position);
        let _ = self.memory.set_zoom(CENTERED_ZOOM);
    }

    /// Hace zoom por defecto en la posición por defecto
    pub fn _zoom_out(&mut self) {
        self.memory.center_at(self.my_position);
        let _ = self.memory.set_zoom(DEFAULT_ZOOM);
    }
}
