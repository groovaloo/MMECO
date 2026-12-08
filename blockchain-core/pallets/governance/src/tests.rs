//! Testes das propostas e votações.
use crate::{self as pallet_governance, Error, Event, Proposals};
use frame_support::{assert_noop, assert_ok, derive_impl, traits::{ConstU32, ConstU64}, BoundedVec};
use pallet_reputation::pallet::Domain;
use sp_runtime::BuildStorage;

frame_support::construct_runtime!(
    pub enum Test { System: frame_system, Reputation: pallet_reputation, Governance: pallet_governance }
);

#[derive_impl(frame_system::config_preludes::TestDefaultConfig)]
impl frame_system::Config for Test {
    type Block = frame_system::mocking::MockBlock<Test>;
}

impl pallet_reputation::Config for Test {
    type RuntimeEvent = RuntimeEvent;
}

impl pallet_governance::Config for Test {
    type RuntimeEvent = RuntimeEvent;
    type MaxDescriptionLen = ConstU32<64>;
    type VotingPeriod = ConstU64<10>; // propostas criadas no bloco 1 acabam no 11
}

fn novo() -> sp_io::TestExternalities {
    let armazenamento = frame_system::GenesisConfig::<Test>::default().build_storage().unwrap();
    let mut ext = sp_io::TestExternalities::new(armazenamento);
    ext.execute_with(|| System::set_block_number(1)); // os eventos só ficam registados a partir do bloco 1
    ext
}

fn propor() {
    let texto: BoundedVec<u8, ConstU32<64>> = b"Reparar o poco".to_vec().try_into().unwrap();
    assert_ok!(Governance::create_proposal(RuntimeOrigin::signed(1), Domain::Agriculture, texto));
}

fn fim_do_prazo() {
    System::set_block_number(11);
}

fn votar(quem: u64, sim: bool) {
    assert_ok!(Governance::vote(RuntimeOrigin::signed(quem), 0, sim));
}

#[test]
fn votos_contam_e_a_maioria_aprova() {
    novo().execute_with(|| {
        propor();
        votar(1, true);
        votar(2, true);
        votar(3, false);
        fim_do_prazo();
        assert_ok!(Governance::close_proposal(RuntimeOrigin::signed(1), 0));
        let p = Proposals::<Test>::get(0).unwrap();
        assert_eq!((p.yes_votes, p.no_votes, p.closed), (2, 1, true));
        System::assert_last_event(Event::ProposalClosed { proposal_id: 0, approved: true }.into());
    });
}

#[test]
fn empate_nao_aprova() {
    novo().execute_with(|| {
        propor();
        votar(1, true);
        votar(2, false);
        fim_do_prazo();
        assert_ok!(Governance::close_proposal(RuntimeOrigin::signed(1), 0));
        System::assert_last_event(Event::ProposalClosed { proposal_id: 0, approved: false }.into());
    });
}

#[test]
fn um_voto_por_conta_e_nada_depois_de_fechar() {
    novo().execute_with(|| {
        propor();
        votar(1, true);
        assert_noop!(Governance::vote(RuntimeOrigin::signed(1), 0, false), Error::<Test>::AlreadyVoted);
        assert_noop!(Governance::vote(RuntimeOrigin::signed(2), 5, true), Error::<Test>::ProposalNotFound);
        fim_do_prazo();
        assert_ok!(Governance::close_proposal(RuntimeOrigin::signed(1), 0));
        assert_noop!(Governance::vote(RuntimeOrigin::signed(2), 0, true), Error::<Test>::VotingClosed);
        assert_noop!(Governance::close_proposal(RuntimeOrigin::signed(1), 0), Error::<Test>::VotingClosed);
    });
}

#[test]
fn ninguem_encerra_antes_do_prazo() {
    novo().execute_with(|| {
        propor();
        votar(1, true);
        System::set_block_number(10);
        assert_noop!(
            Governance::close_proposal(RuntimeOrigin::signed(99), 0),
            Error::<Test>::VotingStillOpen
        );
        votar(2, false); // no último bloco do prazo ainda se vota
    });
}

#[test]
fn depois_do_prazo_ja_nao_se_vota() {
    novo().execute_with(|| {
        propor();
        fim_do_prazo();
        assert_noop!(Governance::vote(RuntimeOrigin::signed(1), 0, true), Error::<Test>::VotingClosed);
    });
}
