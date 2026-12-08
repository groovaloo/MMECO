//! Testes da reputação por domínio.
use crate::{self as pallet_reputation, pallet::Domain, Event};
use frame_support::derive_impl;
use sp_runtime::BuildStorage;

frame_support::construct_runtime!(
    pub enum Test { System: frame_system, Reputation: pallet_reputation }
);

#[derive_impl(frame_system::config_preludes::TestDefaultConfig)]
impl frame_system::Config for Test {
    type Block = frame_system::mocking::MockBlock<Test>;
}

impl pallet_reputation::Config for Test {
    type RuntimeEvent = RuntimeEvent;
}

fn novo() -> sp_io::TestExternalities {
    let armazenamento = frame_system::GenesisConfig::<Test>::default().build_storage().unwrap();
    let mut ext = sp_io::TestExternalities::new(armazenamento);
    ext.execute_with(|| System::set_block_number(1)); // os eventos só ficam registados a partir do bloco 1
    ext
}

#[test]
fn soma_pontos_e_emite_evento() {
    novo().execute_with(|| {
        assert_eq!(Reputation::do_add_reputation(&1, Domain::Energy, 30), 30);
        assert_eq!(Reputation::do_add_reputation(&1, Domain::Energy, 12), 42);
        System::assert_last_event(
            Event::ReputationUpdated { who: 1, domain: Domain::Energy, new_total: 42 }.into(),
        );
    });
}

#[test]
fn cada_dominio_e_cada_conta_contam_separados() {
    novo().execute_with(|| {
        Reputation::do_add_reputation(&1, Domain::Health, 10);
        assert_eq!(Reputation::reputation_of(&1, Domain::Energy), 0);
        assert_eq!(Reputation::reputation_of(&2, Domain::Health), 0);
    });
}

#[test]
fn penalizacao_nunca_fica_negativa() {
    novo().execute_with(|| {
        Reputation::do_add_reputation(&1, Domain::Logistics, 5);
        assert_eq!(Reputation::do_slash_reputation(&1, Domain::Logistics, 50), 0);
    });
}

#[test]
fn soma_enorme_nao_da_a_volta() {
    novo().execute_with(|| {
        Reputation::do_add_reputation(&1, Domain::Energy, u32::MAX);
        assert_eq!(Reputation::do_add_reputation(&1, Domain::Energy, 1), u32::MAX);
    });
}
