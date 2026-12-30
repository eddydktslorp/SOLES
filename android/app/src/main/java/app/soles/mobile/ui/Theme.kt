package app.soles.mobile.ui

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import app.soles.mobile.R

// Noche serrana: azul tinta, superficies profundas, lima eléctrica y lavanda.
val SolesBg = Color(0xFF0B1020)
val SolesSurface = Color(0xFF141C2E)
val SolesSurface2 = Color(0xFF1C273D)
val SolesSurface3 = Color(0xFF27344F)
val SolesInk = Color(0xFFF5F3EC)
val SolesMuted = Color(0xFF9AA7BF)
val SolesAccent = Color(0xFFC7F36B)
val SolesAccentInk = Color(0xFF14210A)
val SolesViolet = Color(0xFF9B8CFF)
val SolesDanger = Color(0xFFFF7E8C)
val SolesBorder = Color(0xFF2A3652)
val SolesHeroTop = Color(0xFF1B2E42)
val SolesHeroBottom = Color(0xFF11192B)
val SolesCream = Color(0xFFF5F3EC)
val SolesIncome = SolesAccent

// Alias de compatibilidad de la iteración anterior.
val SolesPink = SolesViolet
val SolesTeal = SolesAccent
val SolesTealDark = SolesBg
val SolesMint = SolesSurface2
val SolesCoral = SolesDanger
val SolesPaleCoral = SolesSurface3
val SolesSkySoft = SolesSurface3

val SolesDisplay = FontFamily(
    Font(R.font.sora_semibold, weight = FontWeight.SemiBold),
    Font(R.font.sora_bold, weight = FontWeight.Bold),
)
val SolesBody = FontFamily(
    Font(R.font.manrope_regular, weight = FontWeight.Normal),
    Font(R.font.manrope_medium, weight = FontWeight.Medium),
    Font(R.font.manrope_semibold, weight = FontWeight.SemiBold),
    Font(R.font.manrope_bold, weight = FontWeight.Bold),
    Font(R.font.manrope_extrabold, weight = FontWeight.ExtraBold),
)

private val SolesColors = darkColorScheme(
    primary = SolesAccent,
    onPrimary = SolesAccentInk,
    primaryContainer = SolesSurface3,
    onPrimaryContainer = SolesAccent,
    secondary = SolesViolet,
    onSecondary = Color(0xFF130D2D),
    secondaryContainer = SolesSurface3,
    onSecondaryContainer = SolesInk,
    background = SolesBg,
    onBackground = SolesInk,
    surface = SolesSurface,
    onSurface = SolesInk,
    surfaceVariant = SolesSurface2,
    onSurfaceVariant = SolesMuted,
    outline = SolesBorder,
    error = SolesDanger,
)

private val SolesTypography = Typography(
    displayLarge = TextStyle(fontFamily = SolesDisplay, fontWeight = FontWeight.Bold, fontSize = 42.sp, lineHeight = 46.sp),
    headlineLarge = TextStyle(fontFamily = SolesDisplay, fontWeight = FontWeight.SemiBold, fontSize = 30.sp, lineHeight = 36.sp),
    headlineMedium = TextStyle(fontFamily = SolesDisplay, fontWeight = FontWeight.SemiBold, fontSize = 23.sp, lineHeight = 29.sp),
    titleLarge = TextStyle(fontFamily = SolesDisplay, fontWeight = FontWeight.SemiBold, fontSize = 20.sp, lineHeight = 26.sp),
    titleMedium = TextStyle(fontFamily = SolesBody, fontWeight = FontWeight.Bold, fontSize = 16.sp, lineHeight = 22.sp),
    bodyLarge = TextStyle(fontFamily = SolesBody, fontWeight = FontWeight.Medium, fontSize = 15.sp, lineHeight = 22.sp),
    bodyMedium = TextStyle(fontFamily = SolesBody, fontWeight = FontWeight.Normal, fontSize = 13.5.sp, lineHeight = 20.sp),
    labelLarge = TextStyle(fontFamily = SolesBody, fontWeight = FontWeight.Bold, fontSize = 13.5.sp, lineHeight = 18.sp),
    labelMedium = TextStyle(fontFamily = SolesBody, fontWeight = FontWeight.SemiBold, fontSize = 12.sp, lineHeight = 16.sp),
    labelSmall = TextStyle(fontFamily = SolesBody, fontWeight = FontWeight.SemiBold, fontSize = 10.5.sp, lineHeight = 14.sp, letterSpacing = 0.7.sp),
)

@Composable
fun StudioTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = SolesColors, typography = SolesTypography, content = content)
}

/** Alias de compatibilidad para las pantallas existentes. */
@Composable
fun SolesTheme(content: @Composable () -> Unit) = StudioTheme(content)
