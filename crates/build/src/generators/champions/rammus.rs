use super::*;

impl Generator for Rammus {
    fn generate(&mut self) -> MayFail {
        self.take("Magic Damage", Q(Void))?
            .take("Active", W(Void))?
            .take("Monster Magic Damage", E(Void))?
            .edit(E(Void), |e| e.against(Monsters, Formula::Const(0.0)))
            .take("Magic Damage", R(Void))?
            .end()
    }
}
