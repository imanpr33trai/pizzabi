package com.pizzora.contracts

import java.io.File
import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * M3 Kotlin/Rust golden parity (shared contracts): every [CartValidationIssueCode]
 * `@SerialName` must match the canonical wire list in
 * `tools/golden-vectors/pizzora_m3_core_parity.json`, which the Rust core satisfies via
 * `CartValidationIssueCode::as_str` (rust/crates/pizzora-core/tests/m3_core_parity_tests.rs).
 */
class M3IssueCodeSerialNameParityTest {
  private val json = Json { ignoreUnknownKeys = true }

  private fun canonicalCorpus(): File {
    var dir = File(System.getProperty("user.dir")).absoluteFile
    repeat(6) {
      val candidate = File(dir, "tools/golden-vectors/pizzora_m3_core_parity.json")
      if (candidate.isFile) return candidate
      dir = dir.parentFile ?: return candidate
    }
    error("Could not locate the M3 parity corpus from ${System.getProperty("user.dir")}")
  }

  @Test
  fun `every CartValidationIssueCode serial name matches the canonical M3 corpus`() {
    val element = json.parseToJsonElement(canonicalCorpus().readText())
    val names = element.jsonObjectArray("issue_code_serial_names")

    val actual = CartValidationIssueCode.entries.map { code ->
      Json.encodeToString(CartValidationIssueCode.serializer(), code)
        .removeSurrounding("\"")
    }
    assertEquals(
      "CartValidationIssueCode wire names drifted from the canonical M3 corpus",
      names,
      actual,
    )
  }

  private fun kotlinx.serialization.json.JsonElement.jsonObjectArray(field: String): List<String> {
    val obj = this as kotlinx.serialization.json.JsonObject
    val array = obj[field] as kotlinx.serialization.json.JsonArray
    return array.map { (it as kotlinx.serialization.json.JsonPrimitive).content }
  }
}
