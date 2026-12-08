//! Testes dos projetos comunitários: criação, adesão, avaliação e emissão de BuildCoin.
use crate::{self as pallet_projects, Error, Event, NextProjectId, Projects as Registo};
use frame_support::{assert_noop, assert_ok, derive_impl, traits::ConstU128};
use pallet_reputation::pallet::Domain;
use sp_runtime::{BuildStorage, DispatchError};

frame_support::construct_runtime!(
    pub enum Test {
        System: frame_system,
        Balances: pallet_balances,
        Reputation: pallet_reputation,
        Projects: pallet_projects,
    }
);

#[derive_impl(frame_system::config_preludes::TestDefaultConfig)]
impl frame_system::Config for Test {
    type Block = frame_system::mocking::MockBlock<Test>;
    type AccountData = pallet_balances::AccountData<u128>;
}

#[derive_impl(pallet_balances::config_preludes::TestDefaultConfig)]
impl pallet_balances::Config for Test {
    type Balance = u128;
    type ExistentialDeposit = ConstU128<500>; // igual ao do runtime
    type AccountStore = System;
}

impl pallet_reputation::Config for Test {
    type RuntimeEvent = RuntimeEvent;
}

impl pallet_projects::Config for Test {
    type RuntimeEvent = RuntimeEvent;
    type Currency = Balances;
    type EvaluatorOrigin = frame_system::EnsureRoot<u64>;
}

const ANA: u64 = 1;
const RUI: u64 = 2;

fn novo() -> sp_io::TestExternalities {
    let armazenamento = frame_system::GenesisConfig::<Test>::default().build_storage().unwrap();
    let mut ext = sp_io::TestExternalities::new(armazenamento);
    ext.execute_with(|| System::set_block_number(1)); // os eventos só ficam registados a partir do bloco 1
    ext
}

fn criar(quem: u64, area: u32) {
    assert_ok!(Projects::create_project(RuntimeOrigin::signed(quem), Domain::Construction, area));
}

#[test]
fn criar_projeto_numera_e_guarda() {
    novo().execute_with(|| {
        criar(ANA, 100);
        criar(RUI, 50);
        assert_eq!(NextProjectId::<Test>::get(), 2);
        let primeiro = Registo::<Test>::get(0).unwrap();
        assert_eq!((primeiro.creator, primeiro.area_m2, primeiro.assigned_to), (ANA, 100, None));
        System::assert_last_event(Event::ProjectCreated { creator: RUI, project_id: 1 }.into());
    });
}

#[test]
fn so_a_raiz_financia_e_atribui() {
    novo().execute_with(|| {
        assert_noop!(
            Projects::fund_and_assign_project(RuntimeOrigin::signed(ANA), Domain::Energy, 10, 1000, ANA),
            DispatchError::BadOrigin
        );
        assert_ok!(Projects::fund_and_assign_project(RuntimeOrigin::root(), Domain::Energy, 10, 1000, RUI));
        assert_eq!(Registo::<Test>::get(0).unwrap().assigned_to, Some(RUI));
    });
}

#[test]
fn juntar_se_a_um_projeto_livre() {
    novo().execute_with(|| {
        criar(ANA, 100);
        assert_ok!(Projects::join_project(RuntimeOrigin::signed(RUI), 0));
        assert_noop!(Projects::join_project(RuntimeOrigin::signed(ANA), 0), Error::<Test>::AlreadyAssigned);
        assert_noop!(Projects::join_project(RuntimeOrigin::signed(ANA), 9), Error::<Test>::ProjectNotFound);
    });
}

#[test]
fn avaliacao_paga_a_quem_executou_e_da_reputacao() {
    novo().execute_with(|| {
        criar(ANA, 100);
        assert_ok!(Projects::join_project(RuntimeOrigin::signed(RUI), 0));
        assert_ok!(Projects::evaluate_project(RuntimeOrigin::root(), 0, 8));
        // 8 pontos x 150 x 100 m2
        assert_eq!(Balances::free_balance(RUI), 120_000);
        assert_eq!(Balances::free_balance(ANA), 0);
        assert_eq!(Reputation::reputation_of(&RUI, Domain::Construction), 40);
    });
}

#[test]
fn avaliacao_recusa_nota_invalida_repeticao_e_projeto_inexistente() {
    novo().execute_with(|| {
        criar(ANA, 100);
        assert_noop!(
            Projects::evaluate_project(RuntimeOrigin::root(), 0, 11),
            Error::<Test>::InvalidQualityScore
        );
        assert_ok!(Projects::evaluate_project(RuntimeOrigin::root(), 0, 10));
        assert_noop!(
            Projects::evaluate_project(RuntimeOrigin::root(), 0, 10),
            Error::<Test>::AlreadyEvaluated
        );
        assert_noop!(
            Projects::evaluate_project(RuntimeOrigin::root(), 7, 5),
            Error::<Test>::ProjectNotFound
        );
    });
}

#[test]
fn uma_conta_normal_nao_avalia_nem_cria_moeda() {
    novo().execute_with(|| {
        criar(ANA, 1_000_000);
        assert_noop!(
            Projects::evaluate_project(RuntimeOrigin::signed(ANA), 0, 10),
            DispatchError::BadOrigin
        );
        assert_eq!(Balances::total_issuance(), 0);
    });
}

#[test]
fn recompensa_abaixo_do_minimo_e_recusada_em_vez_de_anunciada() {
    novo().execute_with(|| {
        criar(ANA, 1); // 150, abaixo do saldo mínimo de 500
        assert_noop!(
            Projects::evaluate_project(RuntimeOrigin::root(), 0, 1),
            Error::<Test>::RewardBelowMinimum
        );
        assert_eq!(Reputation::reputation_of(&ANA, Domain::Construction), 0);
    });
}

#[test]
fn nota_zero_fica_registada_sem_pagamento() {
    novo().execute_with(|| {
        criar(ANA, 100);
        assert_ok!(Projects::evaluate_project(RuntimeOrigin::root(), 0, 0));
        assert_eq!(Balances::total_issuance(), 0);
        assert_eq!(Registo::<Test>::get(0).unwrap().quality_score, Some(0));
    });
}
