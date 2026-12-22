use hots_data::catalog::Catalog;

#[test]
fn every_catalog_reads_back_from_its_name() {
    for catalog in Catalog::ALL {
        assert_eq!(catalog.name().parse(), Ok(catalog));
        assert_eq!(catalog.to_string(), catalog.name());
    }
    assert!("Effects".parse::<Catalog>().is_err());
    assert!("effect".parse::<Catalog>().is_err());
}

#[test]
fn an_entry_belongs_to_the_catalog_its_class_names() {
    for (class, catalog) in [
        ("CEffectDamage", Some(Catalog::Effect)),
        ("CEffect", Some(Catalog::Effect)),
        ("CAbilEffectTarget", Some(Catalog::Abil)),
        ("CBehaviorBuff", Some(Catalog::Behavior)),
        ("CAccumulatorToken", Some(Catalog::Accumulator)),
        ("CValidatorUnitCompareField", Some(Catalog::Validator)),
        ("CWeaponLegacy", Some(Catalog::Weapon)),
        ("CActorModel", Some(Catalog::Actor)),
        ("CUnit", Some(Catalog::Unit)),
        ("CHero", Some(Catalog::Hero)),
        ("CTalent", Some(Catalog::Talent)),
        ("CUpgrade", Some(Catalog::Upgrade)),
        ("CButton", Some(Catalog::Button)),
        // Other catalogs whose class names start like ours.
        ("CHeroRole", None),
        ("CHeroMastery", None),
        ("CTalentProfile", None),
        ("CEffectdamage", None),
        ("Effect", None),
        ("const", None),
        ("", None),
    ] {
        assert_eq!(Catalog::of_class(class), catalog, "{class}");
    }
}
