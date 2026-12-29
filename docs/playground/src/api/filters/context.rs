use decal::{
    filters::filter_primitives::PrimitiveBuilder,
    prelude::*,
};
use std::{
    cell::RefCell,
    rc::Rc,
};

/// The input of a primitive in a script.
#[derive(Copy, Clone)]
pub(super) enum Input {
    SourceGraphic,
    SourceAlpha,
    /// The primitive at a position of the filter.
    Result(usize),
}

/// Adds a primitive and returns it as an input.
type Step = Box<dyn FnOnce(&Replay<'_>) -> FilterInput>;

/// Records the primitives of a script.
#[derive(Clone, Default)]
pub(super) struct Context(Rc<RefCell<Vec<Step>>>);

impl Context {
    /// Records a primitive.
    pub(super) fn add<T, F>(self, create: F) -> Primitive<T>
    where
        T: 'static,
        F: for<'a> FnOnce(&Replay<'a>) -> PrimitiveBuilder<'a, T> + 'static,
    {
        let mut steps = self.0.borrow_mut();
        let primitive = Primitive {
            idx: steps.len(),
            changes: Rc::default(),
        };
        let changes = Rc::clone(&primitive.changes);

        steps.push(Box::new(move |replay| {
            let mut builder = create(replay);

            for change in changes.take() {
                builder = change(builder);
            }

            builder.into()
        }));

        primitive
    }

    /// Creates a filter with the recorded primitives.
    pub(super) fn into_filter(self) -> Filter {
        Filter::new(|ctx| {
            let mut replay = Replay {
                ctx,
                results: Vec::new(),
            };

            for step in self.0.take() {
                let result = step(&replay);
                replay.results.push(result);
            }
        })
    }
}

/// Adds the recorded primitives to a filter.
pub(super) struct Replay<'a> {
    pub(super) ctx: &'a FilterContext,
    /// The primitives that were added so far.
    results: Vec<FilterInput>,
}

impl Replay<'_> {
    pub(super) fn input(&self, input: Option<Input>) -> Option<FilterInput> {
        match input? {
            Input::SourceGraphic => Some(self.ctx.source_graphic()),
            Input::SourceAlpha => Some(self.ctx.source_alpha()),
            Input::Result(idx) => self.results.get(idx).copied(),
        }
    }

    pub(super) fn inputs(&self, inputs: Vec<Input>) -> Vec<FilterInput> {
        inputs
            .into_iter()
            .filter_map(|input| self.input(Some(input)))
            .collect()
    }
}

/// Changes a property of a primitive.
type Change<T> = Box<dyn for<'a> FnOnce(PrimitiveBuilder<'a, T>) -> PrimitiveBuilder<'a, T>>;

/// A recorded primitive that is shared by the variables of a script.
pub(super) struct Primitive<T> {
    idx: usize,
    changes: Rc<RefCell<Vec<Change<T>>>>,
}

impl<T> Clone for Primitive<T> {
    fn clone(&self) -> Self {
        Self {
            idx: self.idx,
            changes: Rc::clone(&self.changes),
        }
    }
}

impl<T> Primitive<T> {
    /// Records a change.
    pub(super) fn set<F>(self, change: F) -> Self
    where
        F: for<'a> FnOnce(PrimitiveBuilder<'a, T>) -> PrimitiveBuilder<'a, T> + 'static,
    {
        self.changes.borrow_mut().push(Box::new(change));
        self
    }

    /// Returns the primitive as an input.
    pub(super) fn result(&self) -> Input {
        Input::Result(self.idx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_the_same_filter() {
        let ctx = Context::default();
        let flood = ctx.clone().add(|replay| replay.ctx.flood());
        let input = Some(flood.result());
        let offset = ctx
            .clone()
            .add(move |replay| replay.ctx.offset(replay.input(input)));
        let inputs = vec![flood.result(), offset.result(), Input::SourceGraphic];
        ctx.clone()
            .add(move |replay| replay.ctx.merge(replay.inputs(inputs)));

        // changed after it was used
        flood.set(|flood| flood.opacity(0.5));

        let expected = Filter::new(|ctx| {
            let flood = ctx.flood().opacity(0.5);
            let offset = ctx.offset(&flood);
            ctx.merge((flood, offset, ctx.source_graphic()));
        });

        assert_eq!(ctx.into_filter(), expected);
    }
}
