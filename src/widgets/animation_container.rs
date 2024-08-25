use crate::preludes::widget_creation::*;

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum AnimationContainerSequence<A: crate::Animation> {
    Single(A),
    ManyStatic(Vec<A>),
}

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct AnimationContainer<W: Widget, A: crate::Animation> {
    pub widget: W,
    pub sequence: AnimationContainerSequence<A>,
    index: usize,
    prev_transform: Option<Transform>,
    widget_data: WidgetData,
}

impl<W: Widget, A: crate::Animation> AnimationContainer<W, A> {
    pub fn new(sequence: AnimationContainerSequence<A>, widget: W) -> Self {
        Self {
            widget,
            sequence,
            index: 0,
            prev_transform: None,
            widget_data: WidgetData::new(),
        }
    }
}

impl<W: Widget, A: crate::Animation> Widget for AnimationContainer<W, A> {
    fn draw(&mut self, canvas: &mut Canvas) {
        let child_data = self.widget.widget_data();

        match self.sequence {
            AnimationContainerSequence::Single(ref mut animation) => {
                canvas.animate(animation, &child_data.animation_data);
            },
            AnimationContainerSequence::ManyStatic(ref mut many) => {
                match many.get_mut(self.index) {
                    Some(s) => {
                        canvas.set_transform(
                            crate::animate(
                                s,
                                &child_data.animation_data,
                                self.prev_transform.unwrap_or(canvas.original_transform()),
                            ),
                        );

                        if s.is_done(child_data.animation_data.duration().as_secs_f64()) {
                            self.prev_transform = Some(canvas.transform());
                            child_data.animation_data.reset();
                            self.index += 1;
                        }
                    },
                    None => canvas.set_transform(self.prev_transform.unwrap_or(canvas.original_transform())),
                };
            },
        };

        self.widget.draw(canvas);
    }

    fn widget_info(&self) -> WidgetInfo {
        return self.widget.widget_info();
    }

    fn widget_data(&mut self) -> &mut WidgetData {
        return &mut self.widget_data;
    }
}
