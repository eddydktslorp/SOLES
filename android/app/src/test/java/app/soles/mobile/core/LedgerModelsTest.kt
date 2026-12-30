package app.soles.mobile.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class LedgerModelsTest {
    @Test
    fun moneyUsesIntegerMinorUnitsAndSpanishFormat() {
        assertEquals("S/ 1.234,56", formatMinor(123456, "PEN"))
        assertEquals("-US$ 0,50", formatMinor(-50, "USD"))
        assertEquals("€ 1,00", formatMinor(100, "EUR"))
        assertEquals("1,00 CLP", formatMinor(100, "CLP"))
    }

    @Test
    fun amountParserAcceptsCommonInputsAndRejectsInvalidOnes() {
        assertEquals(1850L, parseAmountToMinor("18.50"))
        assertEquals(1850L, parseAmountToMinor("18,50"))
        assertEquals(120000L, parseAmountToMinor("1.200,00"))
        assertEquals(1850L, parseAmountToMinor("18.5"))
        assertNull(parseAmountToMinor(""))
        assertNull(parseAmountToMinor("0"))
        assertNull(parseAmountToMinor("-5"))
        assertNull(parseAmountToMinor("12.345"))
        assertNull(parseAmountToMinor("abc"))
    }

    @Test
    fun labelsAreStableForPeruvianLocale() {
        assertEquals("diciembre 2026", monthLabel("2026-12"))
        assertEquals("30 dic", shortDate("2026-12-30"))
        assertEquals("Cuenta bancaria", kindLabel("bank"))
        assertEquals(TxKind.Transfer, TxKind.fromWire("transfer"))
    }
}
