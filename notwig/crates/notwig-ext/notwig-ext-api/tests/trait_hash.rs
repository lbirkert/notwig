use notwig_ext_api::{ExtensionError, ExtensionTrait, notwig_ext_trait};

#[notwig_ext_trait]
pub trait Alpha {
    async fn one(&self, value: String) -> Result<String, ExtensionError>;
    async fn two(&self, count: u32) -> Result<u32, ExtensionError>;
}

#[notwig_ext_trait]
pub trait Beta {
    async fn two(&self, count: u32) -> Result<u32, ExtensionError>;
    async fn one(&self, value: String) -> Result<String, ExtensionError>;
}

#[notwig_ext_trait]
pub trait Gamma {
    async fn one(&self, value: u64) -> Result<String, ExtensionError>;
    async fn two(&self, count: u32) -> Result<u32, ExtensionError>;
}

#[test]
fn contract_hash_is_order_independent() {
    assert_eq!(
        <dyn Alpha as ExtensionTrait>::HASH,
        <dyn Beta as ExtensionTrait>::HASH
    );
}

#[test]
fn contract_hash_changes_with_signature() {
    assert_ne!(
        <dyn Alpha as ExtensionTrait>::HASH,
        <dyn Gamma as ExtensionTrait>::HASH
    );
}

#[test]
fn contract_carries_the_current_abi_version() {
    assert_eq!(
        <dyn Alpha as ExtensionTrait>::ABI_VERSION,
        notwig_ext_api::ABI_VERSION
    );
}
