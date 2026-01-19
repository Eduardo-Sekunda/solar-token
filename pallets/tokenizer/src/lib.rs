// pallets/tokenizer/src/lib.rs
#![cfg_attr(not(feature = "std"), no_std)]
pub use pallet::*;

#[frame_support::pallet]
pub mod pallet {
    use super::*;
    use frame_support::{pallet_prelude::*, traits::tokens::fungible};
    use frame_system::pallet_prelude::*;

    // ### SECÇÃO: `Estruturas de Dados` (NFT EnergyToken) ###
    #[derive(Encode, Decode, Clone, RuntimeDebug, TypeInfo, MaxEncodedLen)]
    pub struct EnergyToken {
        // id, backing_credit_id, amount_kwh, vintage, metadata
    }

    #[pallet::config]
    pub trait Config: frame_system::Config {
        type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;
        // Dependência do `credit-tracker` para verificar lastro
        type CreditTracker: CreditTrackerInterface<Self::AccountId>;
        // Tipo para Currency, se necessário para taxas
        type Currency: Currency<Self::AccountId>;
    }

    #[pallet::pallet]
    pub struct Pallet<T>(_);

    // ### SECÇÃO: `Itens de Armazenamento` ###
    #[pallet::storage]
    pub(super) type Tokens<T: Config> = StorageMap<_, _, u64, EnergyToken, ValueQuery>;
    #[pallet::storage]
    pub(super) type Balances<T: Config> = StorageDoubleMap<_, _, T::AccountId, _, u64, u64, ValueQuery>;

    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config> {
        TokenMinted { /* ... */ },
        TokenTransferred { /* ... */ },
    }

    #[pallet::error]
    pub enum Error<T> {
        CreditNotBacked,
        // ...
    }

    // ### SECÇÃO: `Funções Chamáveis` ###
    #[pallet::call]
    impl<T: Config> Pallet<T> {
        #[pallet::call_index(0)]
        pub fn mint_from_credits(
            origin: OriginFor<T>,
            credit_id: u64,
            amount: u64
        ) -> DispatchResult {
            // 1. Verificar lastro com `T::CreditTracker`
            // 2. Cunhar token (adicionar a `Tokens` e `Balances`)
            Ok(())
        }

        #[pallet::call_index(1)]
        pub fn transfer(
            origin: OriginFor<T>,
            to: T::AccountId,
            token_id: u64,
            amount: u64
        ) -> DispatchResult {
            // Lógica de transferência entre `Balances`
            Ok(())
        }

        #[pallet::call_index(2)]
        pub fn burn_for_compensation(
            origin: OriginFor<T>,
            token_id: u64,
            amount: u64
        ) -> DispatchResult {
            // Lógica para queimar tokens (alternativa à compensação direta)
            Ok(())
        }
    }
}

// Interface para o `credit-tracker` (deve ser definida em um crate compartilhado)
pub trait CreditTrackerInterface<AccountId> {
    fn verify_and_lock_credit(account: &AccountId, credit_id: u64, amount: u64) -> bool;
}