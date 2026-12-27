import com.ricemath.knots.ErrorKind
import com.ricemath.knots.KnotsException
import com.ricemath.knots.Laurent
import com.ricemath.knots.PdCode
import com.ricemath.knots.Poly2
import com.ricemath.knots.Braid
import com.ricemath.knots.kotlin.*
import java.io.File

private fun need(ok: Boolean, what: String) {
    if (!ok) throw AssertionError(what)
}

private fun camel(snake: String): String {
    val sb = StringBuilder()
    var up = false
    for (c in snake) {
        if (c == '_') up = true else { sb.append(if (up) c.uppercaseChar() else c); up = false }
    }
    return sb.toString()
}

private fun headerNames(): List<String> =
    Regex("\\brm_knots_([a-z0-9_]+)\\(").findAll(File("capi/include/ricemath_knots.h").readText())
        .map { it.groupValues[1] }.distinct().toList()

private fun coverage() {
    val names = headerNames()
    need(names.isNotEmpty(), "the header scan found no function")
    val source = File("kotlin/src/main/kotlin/com/ricemath/knots/kotlin").walkTopDown()
        .filter { it.extension == "kt" }.joinToString("\n") { it.readText() }
    val reasons = File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }
        .associate { line ->
            val parts = line.split("\t")
            need(parts.size == 2 && parts[1].isNotBlank(), "bad line in not-in-this-package.tsv: $line")
            parts[0] to parts[1]
        }
    val missing = names.filter { name ->
        !source.contains("JavaKnots.${camel(name)}(") && name !in reasons
    }
    need(missing.isEmpty(), "no Kotlin call and no line in not-in-this-package.tsv for: " + missing.joinToString())
    for (name in reasons.keys) need(name in names, "not-in-this-package.tsv names $name, which is not in the header")
    println("coverage ok: ${names.size} functions, ${reasons.size} left out with a reason")
}

private fun errors() {
    val e = try {
        writhe(pdCodeOf(listOf(listOf(1, 2, 3, 9))))
        null
    } catch (caught: KnotsException) {
        caught
    }
    need(e != null, "no exception for a bad diagram")
    need(e!!.kind() == ErrorKind.INVALID_INPUT, "kind ${e.kind()}")
    need(e.field().isNotEmpty() && e.reason().isNotEmpty(), "field and reason")
    need(e.argument() == 0, "argument ${e.argument()}")
    val trefoil = pdCodeOf(listOf(listOf(1, 5, 2, 4), listOf(3, 1, 4, 6), listOf(5, 3, 6, 2)))
    try {
        linkingNumber(trefoil, first = 0, second = 7)
        need(false, "no exception for a bad component")
    } catch (caught: KnotsException) {
        need(caught.kind() == ErrorKind.INVALID_INPUT && caught.field() == "j", caught.message ?: "")
    }
    try {
        exponentSum(braidOf(strands = 99, letters = listOf(1)))
        need(false, "no exception for 99 strands")
    } catch (caught: KnotsException) {
        need(caught.kind() == ErrorKind.INVALID_INPUT, caught.message ?: "")
    }
    try {
        isFoxColorable(trefoil, modulus = -1)
        need(false, "no exception for a negative modulus")
    } catch (caught: KnotsException) {
        need(caught.kind() == ErrorKind.INVALID_INPUT, caught.message ?: "")
    }
    need(writhe(trefoil) != 0, "the process still works after errors")
    need(version().isNotEmpty(), "version")
    println("errors ok")
}

private fun pd(text: String): PdCode =
    if (text == "-") pdCodeOf(emptyList())
    else pdCodeOf(text.split(";").map { part -> part.split(",").map { it.toInt() } })

private fun braid(text: String): Braid {
    val parts = text.split(":")
    val letters = if (parts.size > 1 && parts[1].isNotEmpty()) parts[1].split(",").map { it.toInt() } else emptyList()
    return braidOf(strands = parts[0].toInt(), letters = letters)
}

private fun laurent(p: Laurent): String =
    if (p.coeffs().isEmpty()) "" else p.low().toString() + p.coeffs().joinToString("") { ";$it" }

private fun pdText(p: PdCode): String {
    val sb = StringBuilder().append(p.crossings().size)
    for (i in p.crossings().indices) {
        for (label in p.crossings()[i]) sb.append(';').append(label)
        sb.append(';').append(p.signs()[i])
    }
    return sb.toString()
}

private fun homfly(p: Poly2): String {
    var vlo = 64; var vhi = -1; var zlo = 32; var zhi = -1
    for (a in 0 until 64) for (b in 0 until 32) {
        if (p.coeffs()[a][b] != 0L) {
            vlo = minOf(vlo, a); vhi = maxOf(vhi, a); zlo = minOf(zlo, b); zhi = maxOf(zhi, b)
        }
    }
    if (vhi < 0) return "0;0;1;1;0"
    val sb = StringBuilder()
    sb.append(vlo - 32).append(';').append(zlo - 12).append(';').append(vhi - vlo + 1).append(';').append(zhi - zlo + 1)
    for (a in vlo..vhi) for (b in zlo..zhi) sb.append(';').append(p.coeffs()[a][b])
    return sb.toString()
}

private fun bool(v: Boolean) = if (v) "1" else "0"

/** Functions of the header that the replay data does not hold; each one is named in the output. */
private val seen = mutableSetOf<String>()

private fun run(fn: String, row: List<String>): String? {
    val ints = if (row[4] == "-") emptyList() else row[4].split(";")
    val p = row[2]
    val b = row[3]
    return when (fn) {
        "alexander_polynomial" -> laurent(alexanderPolynomial(pd(p)))
        "conway_polynomial" -> laurent(conwayPolynomial(pd(p)))
        "kauffman_bracket" -> laurent(kauffmanBracket(pd(p)))
        "jones_polynomial" -> laurent(jonesPolynomial(pd(p)))
        "knot_determinant" -> knotDeterminant(pd(p)).toString()
        "is_tricolorable" -> bool(isTricolorable(pd(p)))
        "is_alternating" -> bool(isAlternating(pd(p)))
        "is_plus_adequate" -> bool(isPlusAdequate(pd(p)))
        "is_minus_adequate" -> bool(isMinusAdequate(pd(p)))
        "component_count" -> componentCount(pd(p)).toString()
        "seifert_circle_count" -> seifertCircleCount(pd(p)).toString()
        "all_a_state_circles" -> allAStateCircles(pd(p)).toString()
        "all_b_state_circles" -> allBStateCircles(pd(p)).toString()
        "braid_index_lower_bound" -> braidIndexLowerBound(pd(p)).toString()
        "kink_count" -> kinkCount(pd(p)).toString()
        "writhe" -> writhe(pd(p)).toString()
        "arf_invariant" -> arfInvariant(pd(p)).toString()
        "linking_number" -> linkingNumber(pd(p), first = ints[0].toLong(), second = ints[1].toLong()).toString()
        "mirror" -> pdText(mirror(pd(p)))
        "homfly_polynomial" -> homfly(homflyPolynomial(pd(p)))
        "fox_coloring_count" -> foxColoringCount(pd(p), p = ints[0].toLong()).toString()
        "fox_coloring_count_mod" -> foxColoringCountMod(pd(p), modulus = ints[0].toLong()).toString()
        "remove_kinks" -> removeKinks(pd(p)).let { pdText(it.diagram()) + ";" + it.circles() }
        "braid_closure" -> pdText(braidClosure(braid(b)))
        "exponent_sum" -> exponentSum(braid(b)).toString()
        "is_trivial_braid" -> bool(isTrivialBraid(braid(b)))
        "handle_reduce" -> handleReduce(braid(b)).let { it.strands().toString() + it.letters().joinToString("") { x -> ";$x" } }
        "braids_equal" -> b.split("|").let { bool(braidsEqual(braid(it[0]), braid(it[1]))) }
        "sigma_compare" -> b.split("|").let { sigmaCompare(braid(it[0]), braid(it[1])).toString() }
        else -> null
    }
}

private fun replayFile(file: File, counts: IntArray, failures: MutableList<String>) {
    for (line in file.readLines()) {
        if (line.startsWith("#") || line.startsWith("function\t") || line.isBlank()) continue
        val row = line.split("\t")
        val fn = row[0]
        val error = row[5]
        val got: String?
        try {
            got = run(fn, row)
            if (got == null) { seen.add(fn); continue }
            if (error != "-") { failures.add("$fn ${row[1]}: expected error $error, got $got"); continue }
        } catch (e: KnotsException) {
            val want = if (e.kind() == ErrorKind.NO_VALUE) "NoValue" else "InvalidInput:" + e.field()
            if (want != error) failures.add("$fn ${row[1]}: expected $error, got $want")
            counts[1]++; counts[0]++
            continue
        }
        counts[0]++
        if (got != row[6]) failures.add("$fn ${row[1]}: expected ${row[6]}, got $got")
    }
}

private fun replay() {
    val counts = IntArray(2)
    val failures = mutableListOf<String>()
    replayFile(File("tests/fixtures/exact.tsv"), counts, failures)
    File("tests/data").listFiles { f -> f.name.endsWith(".tsv") }!!.sortedBy { it.name }
        .forEach { replayFile(it, counts, failures) }
    println("replay rows: ${counts[0]}, error rows: ${counts[1]}")
    println("The replay data is exact (whole numbers and text); the library has no real-number form, so there is no double and no float replay.")
    for (fn in seen.sorted()) println("no replay data: $fn (rows exist, but the Java replay does not compare this function either, so there is nothing to agree with)")
    need(counts[0] >= 1000 && counts[1] > 0, "too few rows replayed")
    need(failures.isEmpty(), failures.take(20).joinToString("\n") + (if (failures.size > 20) "\n... ${failures.size} failures" else ""))
    println("replay ok")
}

private fun page(outputFile: String) {
    val page = File("kotlin/README.md").readText()
    need(!page.contains("<!-- package: in preparation -->"), "the page still says in preparation")
    need(page.contains(File("kotlin/examples/Example.kt").readText().trim()), "the page lacks the example source")
    need(page.contains(File(outputFile).readText().trim()), "the page lacks the output of the example")
    need(page.contains("## How to read an error"), "the page lacks the error section")
    need(page.contains("error INVALID_INPUT in crossings"), "the page lacks an error example")
    need(page.contains("## Release notes"), "the page lacks the release notes")
    val source = File("kotlin/src/main/kotlin/com/ricemath/knots/kotlin/Knots.kt").readText()
    val tsv = File("kotlin/not-in-this-package.tsv").readText()
    for (name in headerNames()) {
        val fn = camel(name)
        if (source.contains("JavaKnots.$fn(")) {
            need(page.contains("\n### $name\n"), "no section for $name")
            need(page.contains("| `$fn(") , "no table line for $fn")
        } else {
            need(tsv.contains("$name\t") && page.contains("`$name`"), "$name is not explained on the page")
        }
    }
    println("page ok")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page(args.getOrNull(1) ?: throw IllegalArgumentException("page needs the output file of the example"))
        else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
    }
}
