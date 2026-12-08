#![cfg_attr(not(feature = "std"), no_std)]

pub use pallet::*;

#[cfg(test)]
mod tests;

#[frame_support::pallet]
pub mod pallet {
    use frame_support::pallet_prelude::*;
    use frame_support::sp_runtime::Saturating;
    use frame_system::pallet_prelude::*;
    use pallet_reputation::Domain;

    #[pallet::config]
    pub trait Config: frame_system::Config + pallet_reputation::Config {
        /// O tipo de evento que a blockchain vai emitir.
        type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;
        /// Tamanho máximo (em bytes) da descrição de uma proposta.
        #[pallet::constant]
        type MaxDescriptionLen: Get<u32>;
        /// Quantos blocos dura uma votação.
        #[pallet::constant]
        type VotingPeriod: Get<BlockNumberFor<Self>>;
    }

    #[pallet::pallet]
    pub struct Pallet<T>(_);

    #[derive(Clone, Encode, Decode, Eq, PartialEq, RuntimeDebug, TypeInfo, MaxEncodedLen)]
    #[scale_info(skip_type_params(T))]
    pub struct Proposal<T: Config> {
        pub proposer: T::AccountId,
        pub domain: Domain,
        pub description: BoundedVec<u8, T::MaxDescriptionLen>,
        pub yes_votes: u32,
        pub no_votes: u32,
        pub closed: bool,
        /// Primeiro bloco em que já não se vota e a proposta pode ser encerrada.
        pub ends_at: BlockNumberFor<T>,
    }

    #[pallet::storage]
    pub type NextProposalId<T> = StorageValue<_, u32, ValueQuery>;

    #[pallet::storage]
    pub type Proposals<T: Config> = StorageMap<_, Blake2_128Concat, u32, Proposal<T>>;

    #[pallet::storage]
    pub type VotedOn<T: Config> =
        StorageDoubleMap<_, Blake2_128Concat, u32, Blake2_128Concat, T::AccountId, bool, ValueQuery>;

    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config> {
        /// Uma nova proposta foi criada.
        ProposalCreated { proposal_id: u32, domain: Domain },
        /// Um voto foi registado.
        VoteCast { proposal_id: u32, who: T::AccountId, approve: bool },
        /// A proposta foi encerrada e o conselho dissolve-se.
        ProposalClosed { proposal_id: u32, approved: bool },
    }

    #[pallet::error]
    pub enum Error<T> {
        ProposalNotFound,
        VotingClosed,
        AlreadyVoted,
        /// O prazo da votação ainda não terminou.
        VotingStillOpen,
    }

    #[pallet::hooks]
    impl<T: Config> Hooks<BlockNumberFor<T>> for Pallet<T> {}

    #[pallet::call]
    impl<T: Config> Pallet<T> {
        /// Cria uma nova proposta de governação num domínio.
        #[pallet::call_index(0)]
        #[pallet::weight(Weight::from_parts(10_000, 0))]
        pub fn create_proposal(
            origin: OriginFor<T>,
            domain: Domain,
            description: BoundedVec<u8, T::MaxDescriptionLen>,
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;

            let proposal_id = NextProposalId::<T>::mutate(|id| {
                let current = *id;
                *id = id.saturating_add(1);
                current
            });

            Proposals::<T>::insert(
                proposal_id,
                Proposal {
                    proposer: who,
                    domain,
                    description,
                    yes_votes: 0,
                    no_votes: 0,
                    closed: false,
                    ends_at: frame_system::Pallet::<T>::block_number()
                        .saturating_add(T::VotingPeriod::get()),
                },
            );

            Self::deposit_event(Event::ProposalCreated { proposal_id, domain });
            Ok(())
        }

        /// Vota numa proposta em aberto (um voto por conta).
        #[pallet::call_index(1)]
        #[pallet::weight(Weight::from_parts(10_000, 0))]
        pub fn vote(origin: OriginFor<T>, proposal_id: u32, approve: bool) -> DispatchResult {
            let who = ensure_signed(origin)?;

            ensure!(!VotedOn::<T>::get(proposal_id, &who), Error::<T>::AlreadyVoted);

            Proposals::<T>::try_mutate(proposal_id, |maybe_proposal| -> DispatchResult {
                let proposal = maybe_proposal.as_mut().ok_or(Error::<T>::ProposalNotFound)?;
                ensure!(
                    !proposal.closed && frame_system::Pallet::<T>::block_number() < proposal.ends_at,
                    Error::<T>::VotingClosed
                );

                if approve {
                    proposal.yes_votes = proposal.yes_votes.saturating_add(1);
                } else {
                    proposal.no_votes = proposal.no_votes.saturating_add(1);
                }
                Ok(())
            })?;

            VotedOn::<T>::insert(proposal_id, &who, true);
            Self::deposit_event(Event::VoteCast { proposal_id, who, approve });
            Ok(())
        }

        /// Encerra uma votação cujo prazo terminou; o conselho dissolve-se imediatamente.
        #[pallet::call_index(2)]
        #[pallet::weight(Weight::from_parts(10_000, 0))]
        pub fn close_proposal(origin: OriginFor<T>, proposal_id: u32) -> DispatchResult {
            let _who = ensure_signed(origin)?;

            let approved = Proposals::<T>::try_mutate(
                proposal_id,
                |maybe_proposal| -> Result<bool, DispatchError> {
                    let proposal = maybe_proposal.as_mut().ok_or(Error::<T>::ProposalNotFound)?;
                    ensure!(!proposal.closed, Error::<T>::VotingClosed);
                    ensure!(
                        frame_system::Pallet::<T>::block_number() >= proposal.ends_at,
                        Error::<T>::VotingStillOpen
                    );
                    proposal.closed = true;
                    Ok(proposal.yes_votes > proposal.no_votes)
                },
            )?;

            Self::deposit_event(Event::ProposalClosed { proposal_id, approved });
            Ok(())
        }
    }
}
