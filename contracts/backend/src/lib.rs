use soroban_sdk::{Address, Bytes, Env, String, Symbol, contract, contractimpl, contracttype, storage::StorageMap};
use stellar_access::ownable::{self as ownable, Ownable};
use stellar_macros::{default_impl, only_owner};
use stellar_tokens::non_fungible::{
    burnable::NonFungibleBurnable, Base,/*ContractOverrides,*/ NonFungibleToken,
};

#[derive(Clone, Debug)]
#[contracttype]
pub struct TurismMetadata {
    pub lugar_id: String,
    pub nombre_lugar: String,
    pub fecha_visita: u64,
    pub usuario_wallet: Address,
    pub imagen_url: String,
    pub descripcion: String,
    pub raridad: String,
    pub evento_especial: Option<String>,
    pub firma_municipal: Bytes,
}

#[contract]
pub struct NonFungibleTokenContract;

#[contractimpl]
impl NonFungibleTokenContract {
    pub fn __constructor(e: &Env, owner: Address) {
        Base::set_metadata(
            e,
            String::from_str(e, "https://cuernavaca-nft-tour.com"),
            String::from_str(e, "Pasaporte Turístico NFT"),
            String::from_str(e, "CTNFT"),
        );
        ownable::set_owner(e, &owner);
    }

     #[only_owner]
    pub fn mint(
        e: &Env,
        to: Address,
        lugar_id: String,
        nombre_lugar: String,
        imagen_url: String,
        descripcion: String,
        raridad: String,
        evento_especial: Option<String>,
        firma_municipal: Bytes,
    ) -> u32 {
        let token_id = Base::sequential_mint(e, &to);
        let metadata = TurismMetadata {
            lugar_id,
            nombre_lugar,
            fecha_visita: e.ledger().timestamp(),
            usuario_wallet: to.clone(),
            imagen_url,
            descripcion,
            raridad,
            evento_especial,
            firma_municipal,
        };
        let key = Symbol::new(e, &format!("metadata_{}", token_id));
        env.storage().persistent().set(&key, &metadata);
        token_id
    }

    pub fn get_metadata(e: &Env, token_id: u32) -> TurismMetadata {
        let key = Symbol::new(&format!("metadata_{}", token_id));
        e.storage().persistent.get(&key).unwrap()
    }
}

#[default_impl]
#[contractimpl]
impl NonFungibleToken for NonFungibleTokenContract {
    type ContractType = Base;
}

#[default_impl]
#[contractimpl]
impl NonFungibleBurnable for NonFungibleTokenContract {}

#[default_impl]
#[contractimpl]
impl Ownable for NonFungibleTokenContract {}
