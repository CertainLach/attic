//! A member of a pinned path closure.

use sea_orm::entity::prelude::*;

pub type PinObjectModel = Model;

/// A store path that belongs to a pin's closure.
#[derive(Debug, Clone, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "pin_object")]
pub struct Model {
    /// Unique numeric ID of the closure entry.
    #[sea_orm(primary_key)]
    pub id: i64,

    /// ID of the pin this closure member belongs to.
    #[sea_orm(indexed)]
    pub pin_id: i64,

    /// ID of the binary cache the pin belongs to.
    ///
    /// Denormalized from pin so no join is needed in GC.
    #[sea_orm(indexed)]
    pub cache_id: i64,

    /// The hash portion of a store path.
    #[sea_orm(column_type = "String(StringLen::N(32))", indexed)]
    pub store_path_hash: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::pin::Entity",
        from = "Column::PinId",
        to = "super::pin::Column::Id"
    )]
    Pin,

    #[sea_orm(
        belongs_to = "super::cache::Entity",
        from = "Column::CacheId",
        to = "super::cache::Column::Id"
    )]
    Cache,
}

impl Related<super::pin::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Pin.def()
    }
}

impl Related<super::cache::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Cache.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
