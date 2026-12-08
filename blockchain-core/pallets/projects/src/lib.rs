#![cfg_attr(not(feature = "std"), no_std)]

pub use pallet::*;

#[cfg(test)]
mod tests;

#[frame_support::pallet]
pub mod pallet {
    use frame_support::pallet_prelude::*;
    use frame_support::traits::Currency;
    use frame_support::sp_runtime::{
        traits::{Saturating, Zero},
        SaturatedConversion,
    };
    use frame_system::pallet_prelude::*;
    use pallet_reputation::Domain;

    type BalanceOf<T> =
        <<T as Config>::Currency as Currency<<T as frame_system::Config>::AccountId>>::Balance;

    #[pallet::config]
    pub trait Config: frame_system::Config + pallet_reputation::Config {
        /// O tipo de evento que a blockchain vai emitir.
        type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;
        /// A moeda usada para financiar e pagar projetos (BuildCoin).
        type Currency: Currency<Self::AccountId>;
        /// Quem pode avaliar projetos (e, com isso, criar moeda). Hoje a administração;
        /// mais tarde, o conselho temporário.
        type EvaluatorOrigin: EnsureOrigin<<Self as frame_system::Config>::RuntimeOrigin>;
    }

    #[pallet::pallet]
    pub struct Pallet<T>(_);

    #[derive(Clone, Encode, Decode, Eq, PartialEq, RuntimeDebug, TypeInfo, MaxEncodedLen)]
    #[scale_info(skip_type_params(T))]
    pub struct Project<T: Config> {
        pub creator: T::AccountId,
        pub domain: Domain,
        pub area_m2: u32,
        pub assigned_to: Option<T::AccountId>,
        pub funded_amount: BalanceOf<T>,
        pub quality_score: Option<u8>,
    }

    #[pallet::storage]
    pub type NextProjectId<T> = StorageValue<_, u32, ValueQuery>;

    #[pallet::storage]
    pub type Projects<T: Config> = StorageMap<_, Blake2_128Concat, u32, Project<T>>;

    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config> {
        /// Um novo projeto foi proposto por um membro.
        ProjectCreated { creator: T::AccountId, project_id: u32 },
        /// O tesouro pré-financiou um projeto e atribuiu-o a alguém (agente proativo).
        ProjectFunded { project_id: u32, assigned_to: Option<T::AccountId>, amount: BalanceOf<T> },
        /// Um membro juntou-se voluntariamente a um projeto.
        ProjectJoined { project_id: u32, who: T::AccountId },
        /// Um projeto foi avaliado e o BuildCoin correspondente foi emitido.
        ProjectEvaluated { project_id: u32, quality_score: u8, reward: BalanceOf<T> },
    }

    #[pallet::error]
    pub enum Error<T> {
        ProjectNotFound,
        AlreadyAssigned,
        AlreadyEvaluated,
        InvalidQualityScore,
        /// A recompensa não chega ao saldo mínimo da conta: nada seria pago.
        RewardBelowMinimum,
    }

    #[pallet::hooks]
    impl<T: Config> Hooks<BlockNumberFor<T>> for Pallet<T> {}

    #[pallet::call]
    impl<T: Config> Pallet<T> {
        /// Um membro propõe um novo projeto comunitário (fluxo voluntário).
        #[pallet::call_index(0)]
        #[pallet::weight(Weight::from_parts(10_000, 0))]
        pub fn create_project(
            origin: OriginFor<T>,
            domain: Domain,
            area_m2: u32,
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;

            let project_id = NextProjectId::<T>::mutate(|id| {
                let current = *id;
                *id = id.saturating_add(1);
                current
            });

            Projects::<T>::insert(
                project_id,
                Project {
                    creator: who.clone(),
                    domain,
                    area_m2,
                    assigned_to: None,
                    funded_amount: BalanceOf::<T>::default(),
                    quality_score: None,
                },
            );

            Self::deposit_event(Event::ProjectCreated { creator: who, project_id });
            Ok(())
        }

        /// O tesouro comunitário pré-financia um projeto e atribui-o diretamente a
        /// alguém (ex: um agente que identificou uma necessidade da comunidade).
        /// Restrito à origem Root (o "agente planeador" por agora).
        #[pallet::call_index(1)]
        #[pallet::weight(Weight::from_parts(10_000, 0))]
        pub fn fund_and_assign_project(
            origin: OriginFor<T>,
            domain: Domain,
            area_m2: u32,
            funded_amount: BalanceOf<T>,
            assign_to: T::AccountId,
        ) -> DispatchResult {
            ensure_root(origin)?;

            let project_id = NextProjectId::<T>::mutate(|id| {
                let current = *id;
                *id = id.saturating_add(1);
                current
            });

            Projects::<T>::insert(
                project_id,
                Project {
                    creator: assign_to.clone(),
                    domain,
                    area_m2,
                    assigned_to: Some(assign_to.clone()),
                    funded_amount,
                    quality_score: None,
                },
            );

            Self::deposit_event(Event::ProjectFunded {
                project_id,
                assigned_to: Some(assign_to),
                amount: funded_amount,
            });
            Ok(())
        }

        /// Um membro junta-se voluntariamente a um projeto ainda sem responsável.
        #[pallet::call_index(2)]
        #[pallet::weight(Weight::from_parts(10_000, 0))]
        pub fn join_project(origin: OriginFor<T>, project_id: u32) -> DispatchResult {
            let who = ensure_signed(origin)?;

            Projects::<T>::try_mutate(project_id, |maybe_project| -> DispatchResult {
                let project = maybe_project.as_mut().ok_or(Error::<T>::ProjectNotFound)?;
                ensure!(project.assigned_to.is_none(), Error::<T>::AlreadyAssigned);
                project.assigned_to = Some(who.clone());
                Ok(())
            })?;

            Self::deposit_event(Event::ProjectJoined { project_id, who });
            Ok(())
        }

        /// Avalia a qualidade de um projeto concluído, emite BuildCoin proporcional
        /// e atualiza a reputação de quem o executou.
        #[pallet::call_index(3)]
        #[pallet::weight(Weight::from_parts(10_000, 0))]
        pub fn evaluate_project(
            origin: OriginFor<T>,
            project_id: u32,
            quality_score: u8,
        ) -> DispatchResult {
            T::EvaluatorOrigin::ensure_origin(origin)?;
            ensure!(quality_score <= 10, Error::<T>::InvalidQualityScore);

            let mut project =
                Projects::<T>::get(project_id).ok_or(Error::<T>::ProjectNotFound)?;
            ensure!(project.quality_score.is_none(), Error::<T>::AlreadyEvaluated);

            let beneficiary = project.assigned_to.clone().unwrap_or_else(|| project.creator.clone());

            // 150 milliBLD/m² por ponto de qualidade (0-10); nota 10 => 1,50 BLD/m².
            let value_per_m2: u128 = (quality_score as u128).saturating_mul(150);
            let reward_millibld: u128 = value_per_m2.saturating_mul(project.area_m2 as u128);
            let reward: BalanceOf<T> = reward_millibld.saturated_into();

            if !reward.is_zero() {
                ensure!(
                    T::Currency::total_balance(&beneficiary).saturating_add(reward)
                        >= T::Currency::minimum_balance(),
                    Error::<T>::RewardBelowMinimum
                );
                let _ = T::Currency::deposit_creating(&beneficiary, reward);
            }

            let reputation_points = (quality_score as u32).saturating_mul(5);
            pallet_reputation::Pallet::<T>::do_add_reputation(
                &beneficiary,
                project.domain,
                reputation_points,
            );

            project.quality_score = Some(quality_score);
            Projects::<T>::insert(project_id, project);

            Self::deposit_event(Event::ProjectEvaluated { project_id, quality_score, reward });
            Ok(())
        }
    }
}
