package com.pizzora.backend

import com.pizzora.backend.core.db.DatabaseFactory
import com.pizzora.backend.core.config.Phase8FeatureFlags
import com.pizzora.backend.modifiers.ModifierCatalog
import com.pizzora.backend.modifiers.ModifierSelection
import com.pizzora.backend.modifiers.Phase8ModifierPricing
import com.pizzora.backend.modifiers.Phase8Schema
import io.zonky.test.db.postgres.embedded.EmbeddedPostgres
import java.io.File
import java.sql.Connection
import java.util.UUID
import javax.sql.DataSource
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import org.junit.AfterClass
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.BeforeClass
import org.junit.Test

/**
 * M3 Kotlin/Rust golden parity: executes `tools/golden-vectors/pizzora_m3_core_parity.json`
 * against the production modifier evaluation ([Phase8ModifierPricing.evaluate],
 * [ModifierEvaluation.unitPricePaise], [Phase8ModifierPricing.roundHalfUp]) on embedded
 * PostgreSQL. The Rust engine satisfies the same corpus byte-exactly via
 * `rust/crates/pizzora-core/tests/m3_core_parity_tests.rs`.
 */
class M3CartParityVectorTest {
  companion object {
    private val JSON = Json { ignoreUnknownKeys = true }

    private lateinit var pg: EmbeddedPostgres

    @JvmStatic
    @BeforeClass
    fun startInfra() = runBlocking {
      pg = EmbeddedPostgres.builder().start()
      DatabaseFactory.migrateAndConnect(pg.postgresDatabase)
      Phase8TestSupport.applyPhase8Schema(pg.postgresDatabase)
      seedFixtureCatalog(pg.postgresDatabase)
    }

    @JvmStatic
    @AfterClass
    fun stopInfra() {
      pg.close()
    }

    /**
     * Deterministic symbolic-ID mapping shared with the Rust parity test: the UTF-8 bytes
     * of `pizzora-m3:<name>` cycle over the 16 UUID bytes.
     */
    fun fixtureId(name: String): UUID {
      val raw = "pizzora-m3:$name".toByteArray(Charsets.UTF_8)
      val bytes = ByteArray(16) { i -> raw[i % raw.size] }
      var hi = 0L
      var lo = 0L
      for (i in 0..7) hi = (hi shl 8) or (bytes[i].toLong() and 0xff)
      for (i in 8..15) lo = (lo shl 8) or (bytes[i].toLong() and 0xff)
      return UUID(hi, lo)
    }

    private suspend fun seedFixtureCatalog(dataSource: DataSource) {
      val fixture = loadCorpus().cartModifierCatalogFixture
      Phase8TestSupport.withConnection(dataSource) { conn ->
        conn.autoCommit = true
        // Products (with a category FK parent) back the product_toppings/cheeses/sauces FKs.
        conn.prepareStatement(
          "INSERT INTO categories (id, name, sort_order, is_active) VALUES (?, ?, 1, TRUE)",
        ).use { ps ->
          ps.setObject(1, fixtureId("p1-category"))
          ps.setString(2, "M3 Parity Category")
          ps.executeUpdate()
        }
        fixture.products.forEach { p ->
          conn.prepareStatement(
            """INSERT INTO products (id, category_id, name, description, is_veg, is_active, is_taxable)
               VALUES (?, ?, ?, '', TRUE, TRUE, TRUE)""".trimIndent(),
          ).use { ps ->
            ps.setObject(1, fixtureId(p.id))
            ps.setObject(2, fixtureId("p1-category"))
            ps.setString(3, p.id.uppercase())
            ps.executeUpdate()
          }
        }
        fixture.toppings.forEach { t ->
          conn.prepareStatement(
            "INSERT INTO toppings (id, name, is_veg, extra_price_paise, is_active) VALUES (?, ?, ?, ?, ?)",
          ).use { ps ->
            ps.setObject(1, fixtureId(t.id))
            ps.setString(2, t.name)
            ps.setBoolean(3, t.isVeg)
            ps.setLong(4, t.extraPricePaise)
            ps.setBoolean(5, t.isActive)
            ps.executeUpdate()
          }
        }
        fixture.productToppings.forEach { (product, toppings) ->
          conn.prepareStatement(
            "INSERT INTO product_toppings (product_id, topping_id, sort_order) VALUES (?, ?, ?)",
          ).use { ps ->
            toppings.forEachIndexed { index, toppingId ->
              ps.setObject(1, fixtureId(product))
              ps.setObject(2, fixtureId(toppingId))
              ps.setInt(3, index)
              ps.addBatch()
            }
            ps.executeBatch()
          }
        }
        fixture.cheeses.forEach { c ->
          conn.prepareStatement(
            "INSERT INTO cheeses (id, product_id, name, extra_price_paise, is_active, sort_order) VALUES (?, ?, ?, ?, ?, 0)",
          ).use { ps ->
            ps.setObject(1, fixtureId(c.id))
            ps.setObject(2, fixtureId(c.productId))
            ps.setString(3, c.name)
            ps.setLong(4, c.extraPricePaise)
            ps.setBoolean(5, c.isActive)
            ps.executeUpdate()
          }
        }
        fixture.sauces.forEach { s ->
          conn.prepareStatement(
            "INSERT INTO sauces (id, product_id, name, extra_price_paise, is_active, sort_order) VALUES (?, ?, ?, ?, ?, 0)",
          ).use { ps ->
            ps.setObject(1, fixtureId(s.id))
            ps.setObject(2, fixtureId(s.productId))
            ps.setString(3, s.name)
            ps.setLong(4, s.extraPricePaise)
            ps.setBoolean(5, s.isActive)
            ps.executeUpdate()
          }
        }
        fixture.standardToppings.forEachIndexed { index, st ->
          conn.prepareStatement(
            """INSERT INTO standard_toppings
               (id, product_id, name, is_veg, extra_price_paise, is_default, is_active, sort_order)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?)""".trimIndent(),
          ).use { ps ->
            ps.setObject(1, fixtureId(st.id))
            ps.setObject(2, fixtureId(st.productId))
            ps.setString(3, st.name)
            ps.setBoolean(4, st.isVeg)
            ps.setLong(5, st.extraPricePaise)
            ps.setBoolean(6, st.isDefault)
            ps.setBoolean(7, st.isActive)
            ps.setInt(8, index)
            ps.executeUpdate()
          }
        }
        fixture.halfAndHalfConfigs.forEachIndexed { index, h ->
          conn.prepareStatement(
            """INSERT INTO half_and_half_configs
               (id, product_id, name, left_topping_ids, right_topping_ids, half_and_half_surcharge_paise, is_active, sort_order)
               VALUES (?, ?, ?, ?::jsonb, ?::jsonb, ?, ?, ?)""".trimIndent(),
          ).use { ps ->
            ps.setObject(1, fixtureId(h.id))
            ps.setObject(2, fixtureId(h.productId))
            ps.setString(3, h.name)
            ps.setString(4, h.leftToppingIds.joinToString(",", "[", "]") { "\"${fixtureId(it)}\"" })
            ps.setString(5, h.rightToppingIds.joinToString(",", "[", "]") { "\"${fixtureId(it)}\"" })
            ps.setLong(6, h.halfAndHalfSurchargePaise)
            ps.setBoolean(7, h.isActive)
            ps.setInt(8, index)
            ps.executeUpdate()
          }
        }
      }
    }

    private fun canonicalFixture(root: File) =
      File(root, "tools/golden-vectors/pizzora_m3_core_parity.json")

    fun repoRoot(): File {
      var dir = File(System.getProperty("user.dir")).absoluteFile
      repeat(6) {
        if (canonicalFixture(dir).isFile) return dir
        dir = dir.parentFile ?: return dir
      }
      error("Could not locate the M3 parity corpus from ${System.getProperty("user.dir")}")
    }

    private fun loadCorpus(): M3Corpus =
      JSON.decodeFromString<M3Corpus>(canonicalFixture(repoRoot()).readText())
  }

  @Test
  fun `all half-and-half rounding vectors match the production roundHalfUp`() {
    val corpus = loadCorpus()
    for (vector in corpus.halfAndHalfRoundingVectors) {
      val average = Phase8ModifierPricing.roundHalfUp(
        vector.leftHalfBasePaise,
        vector.rightHalfBasePaise,
      )
      assertEquals(vector.id, vector.expectedAveragePaise, average)
    }
  }

  @Test
  fun `all cart modifier evaluation vectors match the production modifier engine`() = runBlocking {
    val corpus = loadCorpus()
    Phase8TestSupport.withConnection(pg.postgresDatabase) { conn ->
      val schema = Phase8Schema.detect(conn)
      val flags = Phase8FeatureFlags()
      val catalog = ModifierCatalog.load(conn, schema, flags)

      for (vector in corpus.cartModifierEvaluationVectors) {
        val productId = fixtureId(vector.productId)
        val selection = ModifierSelection(
          cheeseId = vector.cheeseId?.let { fixtureId(it) },
          sauceId = vector.sauceId?.let { fixtureId(it) },
          standardToppingIds = vector.standardToppingIds.map { fixtureId(it) },
          halfAndHalfConfigId = vector.halfAndHalfConfigId?.let { fixtureId(it) },
          halfAndHalfLeftToppingIds = vector.halfAndHalfLeftToppingIds.map { fixtureId(it) },
          halfAndHalfRightToppingIds = vector.halfAndHalfRightToppingIds.map { fixtureId(it) },
        )
        val extraToppingIds = vector.toppingIds.map { fixtureId(it) }

        val evaluation = Phase8ModifierPricing.evaluate(
          productId = productId,
          selection = selection,
          extraToppingIds = extraToppingIds,
          catalog = catalog,
        )

        val issueCodes = evaluation.issues.map { it.code.name }
        assertEquals(vector.id, vector.expectedIssueCodes, issueCodes)
        assertEquals(
          "${vector.id} availability",
          vector.expectedIsAvailable,
          evaluation.issues.isEmpty(),
        )

        val unitPrice = evaluation.unitPricePaise(
          variantPricePaise = vector.variantPricePaise,
          crustExtraPaise = vector.crustExtraPaise,
          extraToppingIds = extraToppingIds,
          catalog = catalog,
        )
        assertEquals("${vector.id} unit price", vector.expectedUnitPricePaise, unitPrice)

        val expectedViews = vector.expectedStandardViews
        if (expectedViews.isNotEmpty()) {
          assertEquals("${vector.id} standard view count", expectedViews.size, evaluation.standardToppingViews.size)
          expectedViews.forEachIndexed { index, expected ->
            val view = evaluation.standardToppingViews[index]
            assertEquals("${vector.id} standard view id", fixtureId(expected.id).toString(), view.standardToppingId)
            assertEquals("${vector.id} is_default", expected.isDefault, view.isDefault)
            assertEquals("${vector.id} is_removed", expected.isRemoved, view.isRemoved)
            assertEquals("${vector.id} standard view extra", expected.extraPricePaise, view.extraPricePaise)
            assertEquals("${vector.id} standard view availability", expected.isAvailable, view.isAvailable)
          }
        }

        vector.expectedHalfView?.let { expected ->
          val half = requireNotNull(evaluation.halfAndHalfView) { "${vector.id} must produce a half view" }
          assertEquals("${vector.id} half config", fixtureId(expected.configId).toString(), half.halfAndHalfConfigId)
          assertEquals("${vector.id} half surcharge", expected.surchargePaise, half.halfAndHalfSurchargePaise)
          assertEquals("${vector.id} half availability", expected.isAvailable, half.isAvailable)
          if (expected.isAvailable) {
            // The averaged-halves integration: recompute the average through the production
            // primitive exactly as unitPricePaise does.
            val leftBase = vector.variantPricePaise + vector.crustExtraPaise +
              half.leftToppings.fold(0L) { acc, view -> acc + view.extraPricePaise }
            val rightBase = vector.variantPricePaise + vector.crustExtraPaise +
              half.rightToppings.fold(0L) { acc, view -> acc + view.extraPricePaise }
            assertEquals("${vector.id} half average", expected.averagePaise, Phase8ModifierPricing.roundHalfUp(leftBase, rightBase))
          }
        }
      }
    }
  }
}

@Serializable
private data class M3Corpus(
  @SerialName("issue_code_serial_names") val issueCodeSerialNames: List<String> = emptyList(),
  @SerialName("half_and_half_rounding_vectors") val halfAndHalfRoundingVectors: List<M3RoundingVector> = emptyList(),
  @SerialName("cart_modifier_evaluation_vectors") val cartModifierEvaluationVectors: List<M3CartVector> = emptyList(),
  @SerialName("cart_modifier_catalog_fixture") val cartModifierCatalogFixture: M3CatalogFixture,
)

@Serializable
private data class M3RoundingVector(
  val id: String,
  @SerialName("left_half_base_paise") val leftHalfBasePaise: Long,
  @SerialName("right_half_base_paise") val rightHalfBasePaise: Long,
  @SerialName("expected_average_paise") val expectedAveragePaise: Long,
)

@Serializable
private data class M3CartVector(
  val id: String,
  val scenario: String,
  @SerialName("product_id") val productId: String,
  @SerialName("variant_price_paise") val variantPricePaise: Long,
  @SerialName("crust_extra_paise") val crustExtraPaise: Long,
  @SerialName("topping_ids") val toppingIds: List<String> = emptyList(),
  @SerialName("cheese_id") val cheeseId: String? = null,
  @SerialName("sauce_id") val sauceId: String? = null,
  @SerialName("standard_topping_ids") val standardToppingIds: List<String> = emptyList(),
  @SerialName("half_and_half_config_id") val halfAndHalfConfigId: String? = null,
  @SerialName("half_and_half_left_topping_ids") val halfAndHalfLeftToppingIds: List<String> = emptyList(),
  @SerialName("half_and_half_right_topping_ids") val halfAndHalfRightToppingIds: List<String> = emptyList(),
  @SerialName("expected_unit_price_paise") val expectedUnitPricePaise: Long,
  @SerialName("expected_issue_codes") val expectedIssueCodes: List<String> = emptyList(),
  @SerialName("expected_is_available") val expectedIsAvailable: Boolean,
  @SerialName("expected_standard_views") val expectedStandardViews: List<M3ExpectedStandardView> = emptyList(),
  @SerialName("expected_half_view") val expectedHalfView: M3ExpectedHalfView? = null,
)

@Serializable
private data class M3ExpectedStandardView(
  val id: String,
  @SerialName("is_default") val isDefault: Boolean,
  @SerialName("is_removed") val isRemoved: Boolean,
  @SerialName("extra_price_paise") val extraPricePaise: Long,
  @SerialName("is_available") val isAvailable: Boolean,
)

@Serializable
private data class M3ExpectedHalfView(
  @SerialName("config_id") val configId: String,
  @SerialName("surcharge_paise") val surchargePaise: Long,
  @SerialName("left_half_base_paise") val leftHalfBasePaise: Long,
  @SerialName("right_half_base_paise") val rightHalfBasePaise: Long,
  @SerialName("average_paise") val averagePaise: Long,
  @SerialName("is_available") val isAvailable: Boolean,
)

@Serializable
private data class M3CatalogFixture(
  val products: List<M3IdRef> = emptyList(),
  val toppings: List<M3ToppingFixture> = emptyList(),
  @SerialName("product_toppings") val productToppings: Map<String, List<String>> = emptyMap(),
  val cheeses: List<M3PricedFixture> = emptyList(),
  val sauces: List<M3PricedFixture> = emptyList(),
  @SerialName("standard_toppings") val standardToppings: List<M3StandardToppingFixture> = emptyList(),
  @SerialName("half_and_half_configs") val halfAndHalfConfigs: List<M3HalfConfigFixture> = emptyList(),
)

@Serializable
private data class M3IdRef(val id: String)

@Serializable
private data class M3ToppingFixture(
  val id: String,
  val name: String,
  @SerialName("is_veg") val isVeg: Boolean,
  @SerialName("extra_price_paise") val extraPricePaise: Long,
  @SerialName("is_active") val isActive: Boolean,
)

@Serializable
private data class M3PricedFixture(
  val id: String,
  @SerialName("product_id") val productId: String,
  val name: String,
  @SerialName("extra_price_paise") val extraPricePaise: Long,
  @SerialName("is_active") val isActive: Boolean,
)

@Serializable
private data class M3StandardToppingFixture(
  val id: String,
  @SerialName("product_id") val productId: String,
  val name: String,
  @SerialName("is_veg") val isVeg: Boolean,
  @SerialName("extra_price_paise") val extraPricePaise: Long,
  @SerialName("is_default") val isDefault: Boolean,
  @SerialName("is_active") val isActive: Boolean,
)

@Serializable
private data class M3HalfConfigFixture(
  val id: String,
  @SerialName("product_id") val productId: String,
  val name: String,
  @SerialName("left_topping_ids") val leftToppingIds: List<String> = emptyList(),
  @SerialName("right_topping_ids") val rightToppingIds: List<String> = emptyList(),
  @SerialName("half_and_half_surcharge_paise") val halfAndHalfSurchargePaise: Long,
  @SerialName("is_active") val isActive: Boolean,
)
