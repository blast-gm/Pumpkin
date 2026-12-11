/* This file is generated. Do not edit manually. */
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u32)]
pub enum DispenseBehavior {
    ArmorStand,
    Boat,
    BoneMeal,
    Brush,
    CarvedPumpkin,
    Chest,
    Default,
    DefaultProjectile,
    Dropper,
    EmptyBucket,
    Equipment,
    FilledBucket,
    FireCharge,
    FireworkRocket,
    FlintAndSteel,
    GlassBottle,
    Glowstone,
    Honeycomb,
    Minecart,
    Potion,
    Shears,
    ShulkerBox,
    SpawnEgg,
    ThrownPotion,
    Tnt,
    WindCharge,
    WitherSkeletonSkull,
}
impl DispenseBehavior {
    #[doc = "Returns the dispense behavior from a resource name (bare or namespaced)."]
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "minecraft:armor_stand" | "armor_stand" => Some(Self::ArmorStand),
            "minecraft:boat" | "boat" => Some(Self::Boat),
            "minecraft:bone_meal" | "bone_meal" => Some(Self::BoneMeal),
            "minecraft:brush" | "brush" => Some(Self::Brush),
            "minecraft:carved_pumpkin" | "carved_pumpkin" => Some(Self::CarvedPumpkin),
            "minecraft:chest" | "chest" => Some(Self::Chest),
            "minecraft:default" | "default" => Some(Self::Default),
            "minecraft:default_projectile" | "default_projectile" => Some(Self::DefaultProjectile),
            "minecraft:dropper" | "dropper" => Some(Self::Dropper),
            "minecraft:empty_bucket" | "empty_bucket" => Some(Self::EmptyBucket),
            "minecraft:equipment" | "equipment" => Some(Self::Equipment),
            "minecraft:filled_bucket" | "filled_bucket" => Some(Self::FilledBucket),
            "minecraft:fire_charge" | "fire_charge" => Some(Self::FireCharge),
            "minecraft:firework_rocket" | "firework_rocket" => Some(Self::FireworkRocket),
            "minecraft:flint_and_steel" | "flint_and_steel" => Some(Self::FlintAndSteel),
            "minecraft:glass_bottle" | "glass_bottle" => Some(Self::GlassBottle),
            "minecraft:glowstone" | "glowstone" => Some(Self::Glowstone),
            "minecraft:honeycomb" | "honeycomb" => Some(Self::Honeycomb),
            "minecraft:minecart" | "minecart" => Some(Self::Minecart),
            "minecraft:potion" | "potion" => Some(Self::Potion),
            "minecraft:shears" | "shears" => Some(Self::Shears),
            "minecraft:shulker_box" | "shulker_box" => Some(Self::ShulkerBox),
            "minecraft:spawn_egg" | "spawn_egg" => Some(Self::SpawnEgg),
            "minecraft:thrown_potion" | "thrown_potion" => Some(Self::ThrownPotion),
            "minecraft:tnt" | "tnt" => Some(Self::Tnt),
            "minecraft:wind_charge" | "wind_charge" => Some(Self::WindCharge),
            "minecraft:wither_skeleton_skull" | "wither_skeleton_skull" => {
                Some(Self::WitherSkeletonSkull)
            }
            _ => None,
        }
    }
    #[doc = "Returns the numeric ID of the dispense behavior in the synced registry."]
    #[must_use]
    pub const fn id(&self) -> u32 {
        *self as u32
    }
    #[doc = "Returns the fully-qualified resource name of the dispense behavior."]
    #[must_use]
    pub const fn to_name(&self) -> &'static str {
        match self {
            Self::ArmorStand => "minecraft:armor_stand",
            Self::Boat => "minecraft:boat",
            Self::BoneMeal => "minecraft:bone_meal",
            Self::Brush => "minecraft:brush",
            Self::CarvedPumpkin => "minecraft:carved_pumpkin",
            Self::Chest => "minecraft:chest",
            Self::Default => "minecraft:default",
            Self::DefaultProjectile => "minecraft:default_projectile",
            Self::Dropper => "minecraft:dropper",
            Self::EmptyBucket => "minecraft:empty_bucket",
            Self::Equipment => "minecraft:equipment",
            Self::FilledBucket => "minecraft:filled_bucket",
            Self::FireCharge => "minecraft:fire_charge",
            Self::FireworkRocket => "minecraft:firework_rocket",
            Self::FlintAndSteel => "minecraft:flint_and_steel",
            Self::GlassBottle => "minecraft:glass_bottle",
            Self::Glowstone => "minecraft:glowstone",
            Self::Honeycomb => "minecraft:honeycomb",
            Self::Minecart => "minecraft:minecart",
            Self::Potion => "minecraft:potion",
            Self::Shears => "minecraft:shears",
            Self::ShulkerBox => "minecraft:shulker_box",
            Self::SpawnEgg => "minecraft:spawn_egg",
            Self::ThrownPotion => "minecraft:thrown_potion",
            Self::Tnt => "minecraft:tnt",
            Self::WindCharge => "minecraft:wind_charge",
            Self::WitherSkeletonSkull => "minecraft:wither_skeleton_skull",
        }
    }
    #[doc = "Returns all dispense behaviors."]
    #[must_use]
    pub const fn all() -> &'static [Self] {
        &[
            Self::ArmorStand,
            Self::Boat,
            Self::BoneMeal,
            Self::Brush,
            Self::CarvedPumpkin,
            Self::Chest,
            Self::Default,
            Self::DefaultProjectile,
            Self::Dropper,
            Self::EmptyBucket,
            Self::Equipment,
            Self::FilledBucket,
            Self::FireCharge,
            Self::FireworkRocket,
            Self::FlintAndSteel,
            Self::GlassBottle,
            Self::Glowstone,
            Self::Honeycomb,
            Self::Minecart,
            Self::Potion,
            Self::Shears,
            Self::ShulkerBox,
            Self::SpawnEgg,
            Self::ThrownPotion,
            Self::Tnt,
            Self::WindCharge,
            Self::WitherSkeletonSkull,
        ]
    }
}
