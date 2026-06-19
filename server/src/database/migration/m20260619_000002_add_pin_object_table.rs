use sea_orm_migration::prelude::*;

use crate::database::entity::cache;
use crate::database::entity::pin;
use crate::database::entity::pin_object::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20260619_000002_add_pin_object_table"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Entity)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Column::Id)
                            .big_integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Column::PinId).big_integer().not_null())
                    .col(ColumnDef::new(Column::CacheId).big_integer().not_null())
                    .col(
                        ColumnDef::new(Column::StorePathHash)
                            .string_len(32)
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKeyCreateStatement::new()
                            .name("fk_pin_object_pin")
                            .from_tbl(Entity)
                            .from_col(Column::PinId)
                            .to_tbl(pin::Entity)
                            .to_col(pin::Column::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKeyCreateStatement::new()
                            .name("fk_pin_object_cache")
                            .from_tbl(Entity)
                            .from_col(Column::CacheId)
                            .to_tbl(cache::Entity)
                            .to_col(cache::Column::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx-pin-object-pin")
                    .table(Entity)
                    .col(Column::PinId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx-pin-object-cache-hash")
                    .table(Entity)
                    .col(Column::CacheId)
                    .col(Column::StorePathHash)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx-pin-object-pin-hash")
                    .table(Entity)
                    .col(Column::PinId)
                    .col(Column::StorePathHash)
                    .unique()
                    .to_owned(),
            )
            .await?;

        Ok(())
    }
}
