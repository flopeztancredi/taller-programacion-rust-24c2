use std::error::Error;

/// Texturas usadas en el mapa
///
/// # Campos
///
/// Para los aeropuertos, se tienen 4 texturas:
/// - Normal
/// - Seleccionado (click)
/// - Sobrevolado (hover)
/// - Sobrevolado y seleccionado
///
/// Para los aviones, se tiene una sola textura
///
/// # Ejemplo
///
/// ```rust
/// let textures = MapTextures::new(ctx)?;
/// let airport = textures.airport(false, false);
/// let airplane = textures.airplane();
/// ```
pub struct MapTextures {
    airport: walkers::Texture,
    airport_hovered: walkers::Texture,
    airport_selected: walkers::Texture,
    airport_selected_hovered: walkers::Texture,
    airplane: walkers::Texture,
    airplane_hovered: walkers::Texture,
    airplane_selected: walkers::Texture,
    airplane_selected_hovered: walkers::Texture,
}

impl MapTextures {
    /// Recibe un [`egui::Context`] y carga las texturas de los aeropuertos y aviones
    ///
    /// # Ejemplo
    ///
    /// ```rust
    /// let textures = MapTextures::new(ctx)?;
    /// ```
    pub fn new(ctx: &egui::Context) -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            airport: walkers::Texture::new(include_bytes!("../../assets/airport.png"), ctx)?,
            airport_hovered: walkers::Texture::new(
                include_bytes!("../../assets/airport_hovered.png"),
                ctx,
            )?,
            airport_selected: walkers::Texture::new(
                include_bytes!("../../assets/airport_selected.png"),
                ctx,
            )?,
            airport_selected_hovered: walkers::Texture::new(
                include_bytes!("../../assets/airport_selected_hovered.png"),
                ctx,
            )?,
            airplane: walkers::Texture::new(include_bytes!("../../assets/airplane.png"), ctx)?,
            airplane_hovered: walkers::Texture::new(
                include_bytes!("../../assets/airplane_hovered.png"),
                ctx,
            )?,
            airplane_selected: walkers::Texture::new(
                include_bytes!("../../assets/airplane_selected.png"),
                ctx,
            )?,
            airplane_selected_hovered: walkers::Texture::new(
                include_bytes!("../../assets/airplane_selected_hovered.png"),
                ctx,
            )?,
        })
    }

    /// Devuelve una referencia a la textura del aeropuerto según el estado de hover y selección
    pub fn airport(&self, hovered: bool, selected: bool) -> &walkers::Texture {
        if hovered && selected {
            &self.airport_selected_hovered
        } else if selected {
            &self.airport_selected
        } else if hovered {
            &self.airport_hovered
        } else {
            &self.airport
        }
    }

    /// Devuelve una referencia a la textura del avión
    pub fn airplane(&self, hovered: bool, selected: bool) -> &walkers::Texture {
        if hovered && selected {
            &self.airplane_selected_hovered
        } else if selected {
            &self.airplane_selected
        } else if hovered {
            &self.airplane_hovered
        } else {
            &self.airplane
        }
    }
}
