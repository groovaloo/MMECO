//! A regra completa no runtime real: só a administração avalia projetos.
use crate::{AccountId, Balances, Projects, RuntimeCall, RuntimeGenesisConfig, RuntimeOrigin};
use pallet_reputation::pallet::Domain;
use polkadot_sdk::{
    pallet_sudo, sp_io,
    sp_runtime::{traits::Dispatchable, BuildStorage},
};

#[test]
fn so_a_administracao_avalia_um_projeto() {
    let admin = AccountId::new([1; 32]);
    let membro = AccountId::new([2; 32]);
    let genese = RuntimeGenesisConfig {
        sudo: pallet_sudo::GenesisConfig { key: Some(admin.clone()) },
        ..Default::default()
    };
    sp_io::TestExternalities::new(genese.build_storage().unwrap()).execute_with(|| {
        Projects::create_project(RuntimeOrigin::signed(membro.clone()), Domain::Energy, 100).unwrap();
        let avaliar = RuntimeCall::Projects(pallet_projects::Call::evaluate_project {
            project_id: 0,
            quality_score: 10,
        });
        let como_admin = RuntimeCall::Sudo(pallet_sudo::Call::sudo { call: Box::new(avaliar.clone()) });

        assert!(avaliar.dispatch(RuntimeOrigin::signed(membro.clone())).is_err());
        assert!(como_admin.clone().dispatch(RuntimeOrigin::signed(membro.clone())).is_err());
        assert_eq!(Balances::free_balance(&membro), 0);

        como_admin.dispatch(RuntimeOrigin::signed(admin)).unwrap();
        assert_eq!(Balances::free_balance(&membro), 150_000);
    });
}
