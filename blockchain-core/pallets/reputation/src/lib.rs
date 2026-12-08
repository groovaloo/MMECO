#![cfg_attr(not(feature = "std"), no_std)]

pub use pallet::*;

#[cfg(test)]
mod tests;

#[frame_support::pallet]
pub mod pallet {
    use frame_support::pallet_prelude::*;
    use frame_system::pallet_prelude::*;

    #[derive(Clone, Copy, Encode, Decode, Eq, PartialEq, RuntimeDebug, TypeInfo, MaxEncodedLen)]
    pub enum Domain {
        Agriculture,
        Construction,
        Energy,
        Governance,
        Health,
        Logistics,
    }

    #[pallet::config]
    pub trait Config: frame_system::Config {
        /// O tipo de evento que a blockchain vai emitir.
        type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;
    }

    #[pallet::pallet]
    pub struct Pallet<T>(_);

    #[pallet::storage]
    pub type ReputationOf<T: Config> =
        StorageDoubleMap<_, Blake2_128Concat, T::AccountId, Blake2_128Concat, Domain, u32, ValueQuery>;

    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config> {
        /// Evento disparado quando a reputação de uma conta é atualizada.
        ReputationUpdated { who: T::AccountId, domain: Domain, new_total: u32 },
    }

    #[pallet::error]
    pub enum Error<T> {
        /// Reputação não pode ser negativa
        ReputationTooLow,
    }

    #[pallet::hooks]
    impl<T: Config> Hooks<BlockNumberFor<T>> for Pallet<T> {}

    #[pallet::call]
    impl<T: Config> Pallet<T> {}

    impl<T: Config> Pallet<T> {
        /// Chamado por outras pallets (ex: projects) quando uma contribuição é validada.
        pub fn do_add_reputation(who: &T::AccountId, domain: Domain, points: u32) -> u32 {
            let new_total = ReputationOf::<T>::mutate(who, domain, |rep| {
                *rep = rep.saturating_add(points);
                *rep
            });
            Self::deposit_event(Event::ReputationUpdated {
                who: who.clone(),
                domain,
                new_total,
            });
            new_total
        }

        /// Reduz reputação (ex: decaimento por inatividade, ou penalização).
        pub fn do_slash_reputation(who: &T::AccountId, domain: Domain, points: u32) -> u32 {
            let new_total = ReputationOf::<T>::mutate(who, domain, |rep| {
                *rep = rep.saturating_sub(points);
                *rep
            });
            Self::deposit_event(Event::ReputationUpdated {
                who: who.clone(),
                domain,
                new_total,
            });
            new_total
        }

        pub fn reputation_of(who: &T::AccountId, domain: Domain) -> u32 {
            ReputationOf::<T>::get(who, domain)
        }
    }
}
