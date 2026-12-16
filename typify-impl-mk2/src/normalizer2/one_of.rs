use crate::{
    normalizer2::{Normalizer2, Simplify2State},
    schemalet::{SchemaRef, SchemaletMetadata},
};

impl Normalizer2 {
    pub(super) fn simplify2_one_of(
        &self,
        schema_ref: &SchemaRef,
        metadata: &SchemaletMetadata,
        subs: &[SchemaRef],
    ) -> Simplify2State {
        todo!()
    }
}
