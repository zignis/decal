use crate::filters::{
    Filter,
    presets::Preset,
    primitives::TransferFunction,
};

const MIN_LEVELS: u8 = 2;
const MAX_LEVELS: u8 = 255;

impl Filter {
    /// Creates a poster filter effect by reducing the number of discrete color
    /// levels per RGB channel.
    pub fn posterize(levels: u8) -> Self {
        let levels = levels.clamp(MIN_LEVELS, MAX_LEVELS);
        let mut values = Vec::with_capacity(levels as usize);

        for i in 0..levels {
            let value = f32::from(i) / f32::from(levels - 1);
            values.push(value.clamp(0.0, 1.0));
        }

        Self::preset(Preset::Posterize(levels), move |ctx| {
            ctx.component_transfer()
                .func_rgb(TransferFunction::discrete(values))
                .finish();
        })
    }
}
