use {
    crate::{model::Dragons, yew::ReduceApply},
    alloc::rc::Rc,
    yew::Reducible,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DragonsAction {
    AllyFire(u16),
    AllyEarth(u16),
    AllyChemtech(u16),
    EnemyEarth(u16),
}

impl ReduceApply for Dragons {
    type Action = DragonsAction;

    fn apply(&mut self, action: Self::Action) {
        match action {
            Self::Action::AllyFire(value) => self.ally.fire = value,
            Self::Action::AllyEarth(value) => self.ally.earth = value,
            Self::Action::AllyChemtech(value) => self.ally.chemtech = value,
            Self::Action::EnemyEarth(value) => self.enemy.earth = value,
        }
    }
}

impl Reducible for Dragons {
    type Action = DragonsAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut new = self;
        let new_mut = Rc::make_mut(&mut new);

        new_mut.apply(action);
        new
    }
}
