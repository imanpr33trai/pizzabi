//! M3 golden parity corpus consumer (`tools/golden-vectors/pizzora_m3_core_parity.json`).
//!
//! The corpus encodes the canonical business rules of record (the accepted Kotlin behavior
//! on `ui-ux-changes`); the same file is executed against the Kotlin backend by
//! `backend/src/test/kotlin/com/pizzora/backend/M3CartParityVectorTest.kt` and against the
//! Kotlin shared contracts by `M3IssueCodeSerialNameParityTest`. Both stacks must satisfy
//! every vector byte-exactly.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use pizzora_core::{
    CartItemInput, CartValidation, CartValidationIssueCode, CatalogCheeseRef, CatalogCrustRef,
    CatalogHalfAndHalfConfigRef, CatalogProductRef, CatalogRefLookup, CatalogSauceRef,
    CatalogStandardToppingRef, CatalogToppingRef, CatalogVariantRef, HalfAndHalfInput,
    PricingEngine, SizeCode,
};
use serde::Deserialize;
use uuid::Uuid;

fn corpus_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("tools")
        .join("golden-vectors")
        .join("pizzora_m3_core_parity.json")
}

#[derive(Debug, Deserialize)]
struct M3Corpus {
    issue_code_serial_names: Vec<String>,
    half_and_half_rounding_vectors: Vec<RoundingVector>,
    cart_modifier_evaluation_vectors: Vec<CartVector>,
    cart_modifier_catalog_fixture: CatalogFixture,
}

#[derive(Debug, Deserialize)]
struct RoundingVector {
    #[allow(dead_code)]
    id: String,
    #[serde(rename = "left_half_base_paise")]
    left_half_base_paise: i64,
    #[serde(rename = "right_half_base_paise")]
    right_half_base_paise: i64,
    #[serde(rename = "expected_average_paise")]
    expected_average_paise: i64,
}

#[derive(Debug, Deserialize)]
struct CartVector {
    #[allow(dead_code)]
    id: String,
    #[allow(dead_code)]
    scenario: String,
    #[serde(rename = "product_id")]
    product_id: String,
    #[serde(rename = "variant_price_paise")]
    variant_price_paise: i64,
    #[serde(rename = "crust_extra_paise")]
    crust_extra_paise: i64,
    #[serde(rename = "topping_ids")]
    topping_ids: Vec<String>,
    #[serde(rename = "cheese_id")]
    cheese_id: Option<String>,
    #[serde(rename = "sauce_id")]
    sauce_id: Option<String>,
    #[serde(rename = "standard_topping_ids")]
    standard_topping_ids: Vec<String>,
    #[serde(rename = "half_and_half_config_id")]
    half_and_half_config_id: Option<String>,
    #[serde(rename = "half_and_half_left_topping_ids")]
    half_and_half_left_topping_ids: Vec<String>,
    #[serde(rename = "half_and_half_right_topping_ids")]
    half_and_half_right_topping_ids: Vec<String>,
    #[serde(rename = "expected_unit_price_paise")]
    expected_unit_price_paise: i64,
    #[serde(rename = "expected_issue_codes")]
    expected_issue_codes: Vec<String>,
    #[serde(rename = "expected_is_available")]
    expected_is_available: bool,
    #[serde(rename = "expected_standard_views", default)]
    expected_standard_views: Vec<ExpectedStandardView>,
    #[serde(rename = "expected_half_view", default)]
    expected_half_view: Option<ExpectedHalfView>,
}

#[derive(Debug, Deserialize)]
struct ExpectedStandardView {
    id: String,
    #[serde(rename = "is_default")]
    is_default: bool,
    #[serde(rename = "is_removed")]
    is_removed: bool,
    #[serde(rename = "extra_price_paise")]
    extra_price_paise: i64,
    #[serde(rename = "is_available")]
    is_available: bool,
}

#[derive(Debug, Deserialize)]
struct ExpectedHalfView {
    #[serde(rename = "config_id")]
    config_id: String,
    #[serde(rename = "surcharge_paise")]
    surcharge_paise: i64,
    #[serde(rename = "left_half_base_paise")]
    left_half_base_paise: i64,
    #[serde(rename = "right_half_base_paise")]
    right_half_base_paise: i64,
    #[serde(rename = "average_paise")]
    average_paise: i64,
    #[serde(rename = "is_available")]
    is_available: bool,
}

#[derive(Debug, Deserialize)]
struct CatalogFixture {
    #[allow(dead_code)]
    products: Vec<FixtureProduct>,
    toppings: Vec<FixtureTopping>,
    #[serde(rename = "product_toppings")]
    product_toppings: HashMap<String, Vec<String>>,
    cheeses: Vec<FixtureCheese>,
    sauces: Vec<FixtureSauce>,
    #[serde(rename = "standard_toppings")]
    standard_toppings: Vec<FixtureStandardTopping>,
    #[serde(rename = "half_and_half_configs")]
    half_and_half_configs: Vec<FixtureHalfConfig>,
}

#[derive(Debug, Deserialize)]
struct FixtureProduct {
    #[allow(dead_code)]
    id: String,
}

#[derive(Debug, Deserialize)]
struct FixtureTopping {
    id: String,
    #[allow(dead_code)]
    name: String,
    #[allow(dead_code)]
    is_veg: bool,
    #[serde(rename = "extra_price_paise")]
    extra_price_paise: i64,
    #[serde(rename = "is_active")]
    is_active: bool,
}

#[derive(Debug, Deserialize)]
struct FixtureCheese {
    id: String,
    #[serde(rename = "product_id")]
    product_id: String,
    #[allow(dead_code)]
    name: String,
    #[serde(rename = "extra_price_paise")]
    extra_price_paise: i64,
    #[serde(rename = "is_active")]
    is_active: bool,
}

#[derive(Debug, Deserialize)]
struct FixtureSauce {
    id: String,
    #[serde(rename = "product_id")]
    product_id: String,
    #[allow(dead_code)]
    name: String,
    #[serde(rename = "extra_price_paise")]
    extra_price_paise: i64,
    #[serde(rename = "is_active")]
    is_active: bool,
}

#[derive(Debug, Deserialize)]
struct FixtureStandardTopping {
    id: String,
    #[serde(rename = "product_id")]
    product_id: String,
    #[allow(dead_code)]
    name: String,
    #[allow(dead_code)]
    is_veg: bool,
    #[serde(rename = "extra_price_paise")]
    extra_price_paise: i64,
    #[serde(rename = "is_default")]
    is_default: bool,
    #[serde(rename = "is_active")]
    is_active: bool,
}

#[derive(Debug, Deserialize)]
struct FixtureHalfConfig {
    id: String,
    #[serde(rename = "product_id")]
    product_id: String,
    #[allow(dead_code)]
    name: String,
    #[serde(rename = "left_topping_ids")]
    left_topping_ids: Vec<String>,
    #[serde(rename = "right_topping_ids")]
    right_topping_ids: Vec<String>,
    #[serde(rename = "half_and_half_surcharge_paise")]
    half_and_half_surcharge_paise: i64,
    #[serde(rename = "is_active")]
    is_active: bool,
}

/// Deterministic symbolic-ID -> UUID mapping shared with the Kotlin parity tests:
/// the UTF-8 bytes of `"pizzora-m3:" + name` are cycled over the 16 UUID bytes.
fn fixture_id(name: &str) -> Uuid {
    let raw = format!("pizzora-m3:{name}").into_bytes();
    let mut bytes = [0u8; 16];
    for (i, slot) in bytes.iter_mut().enumerate() {
        *slot = raw[i % raw.len()];
    }
    Uuid::from_bytes(bytes)
}

fn build_lookup(fixture: &CatalogFixture) -> CatalogRefLookup {
    let mut lookup = CatalogRefLookup::default();

    let product_ids: Vec<(String, Uuid)> = fixture
        .products
        .iter()
        .map(|p| (p.id.clone(), fixture_id(&p.id)))
        .collect();
    // Products are referenced by id only through `product_id` strings in the fixture rows.
    for (name, id) in &product_ids {
        lookup.products.insert(
            *id,
            CatalogProductRef {
                id: *id,
                name: name.to_uppercase(),
                is_veg: true,
                is_taxable: true,
                is_effective_active: true,
                image_url: None,
            },
        );
    }
    // A default variant/crust pair for every product so cart evaluation can resolve them.
    for (name, product_id) in &product_ids {
        let variant_id = fixture_id(&format!("{name}-variant"));
        lookup.variants.insert(
            variant_id,
            CatalogVariantRef {
                id: variant_id,
                product_id: *product_id,
                size_code: SizeCode::Medium,
                price_paise: 0,
                is_active: true,
            },
        );
        let crust_id = fixture_id(&format!("{name}-crust"));
        lookup.crusts.insert(
            crust_id,
            CatalogCrustRef {
                id: crust_id,
                name: "Classic".to_owned(),
                extra_price_paise: 0,
                is_active: true,
            },
        );
    }

    for t in &fixture.toppings {
        lookup.toppings.insert(
            fixture_id(&t.id),
            CatalogToppingRef {
                id: fixture_id(&t.id),
                name: t.name.clone(),
                is_veg: t.is_veg,
                extra_price_paise: t.extra_price_paise,
                is_active: t.is_active,
            },
        );
    }
    for (product, toppings) in &fixture.product_toppings {
        let product_id = fixture_id(product);
        lookup.product_toppings.insert(
            product_id,
            toppings
                .iter()
                .map(
                    |tid| pizzora_core::cart_validation::CatalogProductToppingRef {
                        product_id,
                        topping_id: fixture_id(tid),
                    },
                )
                .collect(),
        );
    }
    for c in &fixture.cheeses {
        lookup.cheeses.insert(
            fixture_id(&c.id),
            CatalogCheeseRef {
                id: fixture_id(&c.id),
                product_id: fixture_id(&c.product_id),
                name: c.name.clone(),
                extra_price_paise: c.extra_price_paise,
                is_active: c.is_active,
            },
        );
    }
    for s in &fixture.sauces {
        lookup.sauces.insert(
            fixture_id(&s.id),
            CatalogSauceRef {
                id: fixture_id(&s.id),
                product_id: fixture_id(&s.product_id),
                name: s.name.clone(),
                extra_price_paise: s.extra_price_paise,
                is_active: s.is_active,
            },
        );
    }
    let mut order: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for st in &fixture.standard_toppings {
        let id = fixture_id(&st.id);
        order
            .entry(fixture_id(&st.product_id))
            .or_default()
            .push(id);
        lookup.standard_toppings.insert(
            id,
            CatalogStandardToppingRef {
                id,
                product_id: fixture_id(&st.product_id),
                name: st.name.clone(),
                is_veg: st.is_veg,
                extra_price_paise: st.extra_price_paise,
                is_default: st.is_default,
                is_active: st.is_active,
            },
        );
    }
    lookup.standard_topping_order = order;
    for h in &fixture.half_and_half_configs {
        lookup.half_and_half_configs.insert(
            fixture_id(&h.id),
            CatalogHalfAndHalfConfigRef {
                id: fixture_id(&h.id),
                product_id: fixture_id(&h.product_id),
                name: h.name.clone(),
                left_topping_ids: h.left_topping_ids.iter().map(|t| fixture_id(t)).collect(),
                right_topping_ids: h.right_topping_ids.iter().map(|t| fixture_id(t)).collect(),
                half_and_half_surcharge_paise: h.half_and_half_surcharge_paise,
                is_active: h.is_active,
            },
        );
    }
    lookup
}

#[test]
fn m3_issue_code_serial_names_match_core() {
    let corpus: M3Corpus =
        serde_json::from_str(&fs::read_to_string(corpus_path()).expect("corpus readable"))
            .expect("corpus parses");
    // Declaration order of `CartValidationIssueCode` must track the canonical wire list.
    let variants = [
        CartValidationIssueCode::ProductUnavailable,
        CartValidationIssueCode::VariantUnavailable,
        CartValidationIssueCode::CrustUnavailable,
        CartValidationIssueCode::ToppingUnavailable,
        CartValidationIssueCode::InvalidQuantity,
        CartValidationIssueCode::VariantProductMismatch,
        CartValidationIssueCode::CheeseUnavailable,
        CartValidationIssueCode::SauceUnavailable,
        CartValidationIssueCode::StandardToppingUnavailable,
        CartValidationIssueCode::HalfAndHalfUnavailable,
        CartValidationIssueCode::HalfAndHalfToppingLimitExceeded,
        CartValidationIssueCode::HalfAndHalfLeftRightOverlap,
        CartValidationIssueCode::StandardToppingNotInProduct,
        CartValidationIssueCode::CheeseNotInProduct,
        CartValidationIssueCode::SauceNotInProduct,
        CartValidationIssueCode::HalfAndHalfConfigNotInProduct,
    ];
    assert_eq!(
        variants.len(),
        corpus.issue_code_serial_names.len(),
        "corpus must enumerate every issue code"
    );
    for (variant, serial) in variants.iter().zip(&corpus.issue_code_serial_names) {
        assert_eq!(
            variant.as_str(),
            serial,
            "issue code wire name drifted from the Kotlin @SerialName of record"
        );
    }
}

#[test]
fn m3_half_and_half_rounding_vectors_match_core() {
    let corpus: M3Corpus =
        serde_json::from_str(&fs::read_to_string(corpus_path()).expect("corpus readable"))
            .expect("corpus parses");
    for vector in &corpus.half_and_half_rounding_vectors {
        // left/right half bases are produced by variant + crust + per-half extras; driving
        // the engine with variant = crust = 0 and one extra per side yields exactly those
        // bases, so `expected_average_paise` is asserted against the core ROUND_HALF_UP.
        let input = HalfAndHalfInput {
            left_topping_extras: vec![vector.left_half_base_paise],
            right_topping_extras: vec![vector.right_half_base_paise],
            surcharge_paise: 0,
        };
        let unit = PricingEngine::calculate_unit_price_paise(0, 0, 0, 0, 0, &[], Some(&input))
            .unwrap_or_else(|e| panic!("{} overflowed: {e}", vector.id));
        assert_eq!(
            unit, vector.expected_average_paise,
            "rounding vector {} diverged",
            vector.id
        );
    }
}

#[test]
fn m3_cart_modifier_evaluation_vectors_match_core() {
    let corpus: M3Corpus =
        serde_json::from_str(&fs::read_to_string(corpus_path()).expect("corpus readable"))
            .expect("corpus parses");
    for vector in &corpus.cart_modifier_evaluation_vectors {
        let mut lookup = build_lookup(&corpus.cart_modifier_catalog_fixture);
        let product_id = fixture_id(&vector.product_id);
        let variant_id = fixture_id(&format!("{}-variant", vector.product_id));
        let crust_id = fixture_id(&format!("{}-crust", vector.product_id));
        // The corpus drives variant and crust prices per vector.
        lookup.variants.get_mut(&variant_id).unwrap().price_paise = vector.variant_price_paise;
        lookup.crusts.get_mut(&crust_id).unwrap().extra_price_paise = vector.crust_extra_paise;

        let item = CartItemInput {
            id: None,
            product_id: product_id.to_string(),
            variant_id: variant_id.to_string(),
            crust_id: crust_id.to_string(),
            topping_ids: vector
                .topping_ids
                .iter()
                .map(|t| fixture_id(t).to_string())
                .collect(),
            quantity: 1,
            cheese_id: vector.cheese_id.as_ref().map(|c| fixture_id(c).to_string()),
            sauce_id: vector.sauce_id.as_ref().map(|s| fixture_id(s).to_string()),
            standard_topping_ids: vector
                .standard_topping_ids
                .iter()
                .map(|t| fixture_id(t).to_string())
                .collect(),
            half_and_half_config_id: vector
                .half_and_half_config_id
                .as_ref()
                .map(|c| fixture_id(c).to_string()),
            half_and_half_left_topping_ids: vector
                .half_and_half_left_topping_ids
                .iter()
                .map(|t| fixture_id(t).to_string())
                .collect(),
            half_and_half_right_topping_ids: vector
                .half_and_half_right_topping_ids
                .iter()
                .map(|t| fixture_id(t).to_string())
                .collect(),
        };

        let parsed = CartValidation::validate_and_parse_inputs(&[item])
            .unwrap_or_else(|e| panic!("{} parse failed: {e}", vector.id));
        let summary = CartValidation::evaluate_cart(&parsed, &lookup)
            .unwrap_or_else(|e| panic!("{} evaluation failed: {e}", vector.id));
        assert_eq!(
            summary.items.len(),
            1,
            "{} must evaluate one item",
            vector.id
        );
        let evaluated = &summary.items[0];

        assert_eq!(
            evaluated.unit_price_paise, vector.expected_unit_price_paise,
            "{} unit price diverged",
            vector.id
        );
        let issue_codes: Vec<String> = evaluated
            .issues
            .iter()
            .map(|issue| issue.code.as_str().to_owned())
            .collect();
        assert_eq!(
            issue_codes, vector.expected_issue_codes,
            "{} issue codes diverged",
            vector.id
        );
        assert_eq!(
            evaluated.is_available, vector.expected_is_available,
            "{} availability diverged",
            vector.id
        );

        if !vector.expected_standard_views.is_empty() {
            assert_eq!(
                evaluated.standard_toppings.len(),
                vector.expected_standard_views.len(),
                "{} standard topping view count diverged",
                vector.id
            );
            for (view, expected) in evaluated
                .standard_toppings
                .iter()
                .zip(&vector.expected_standard_views)
            {
                assert_eq!(
                    view.standard_topping_id,
                    fixture_id(&expected.id).to_string(),
                    "{} standard view id diverged",
                    vector.id
                );
                assert_eq!(
                    view.is_default, expected.is_default,
                    "{} is_default diverged",
                    vector.id
                );
                assert_eq!(
                    view.is_removed, expected.is_removed,
                    "{} is_removed diverged",
                    vector.id
                );
                assert_eq!(
                    view.extra_price_paise, expected.extra_price_paise,
                    "{} standard view extra diverged",
                    vector.id
                );
                assert_eq!(
                    view.is_available, expected.is_available,
                    "{} standard view availability diverged",
                    vector.id
                );
            }
        }

        if let Some(expected_half) = &vector.expected_half_view {
            let half = evaluated
                .half_and_half
                .as_ref()
                .unwrap_or_else(|| panic!("{} must produce a half view", vector.id));
            assert_eq!(
                half.config_id,
                fixture_id(&expected_half.config_id).to_string(),
                "{} half config diverged",
                vector.id
            );
            assert_eq!(
                half.surcharge_paise, expected_half.surcharge_paise,
                "{} half surcharge diverged",
                vector.id
            );
            assert_eq!(
                half.left_half_base_paise, expected_half.left_half_base_paise,
                "{} left base diverged",
                vector.id
            );
            assert_eq!(
                half.right_half_base_paise, expected_half.right_half_base_paise,
                "{} right base diverged",
                vector.id
            );
            assert_eq!(
                half.average_paise, expected_half.average_paise,
                "{} half average diverged",
                vector.id
            );
            assert_eq!(
                half.is_available, expected_half.is_available,
                "{} half availability diverged",
                vector.id
            );
        }
    }
}
