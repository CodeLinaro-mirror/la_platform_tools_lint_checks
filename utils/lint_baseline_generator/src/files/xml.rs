/// Used to format the XML that gets saved to the baseline file:
/// - Indentation, including putting attributes on their own line with the
///   proper indentation vis a vis the element they belong to.
/// - An extra newline after each `<issue>` element.
/// - Some other nonsense....this XSLT is also AI generated and shoould
///   be viewed with some suspicion...but it works :)
pub const XSLT_STYLESHEET: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:output method="xml" indent="no" encoding="UTF-8"/>
    <xsl:strip-space elements="*"/>

    <xsl:template name="indent">
        <xsl:param name="depth" select="0"/>
        <xsl:if test="$depth > 0">
            <xsl:text>    </xsl:text>
            <xsl:call-template name="indent">
                <xsl:with-param name="depth" select="$depth - 1"/>
            </xsl:call-template>
        </xsl:if>
    </xsl:template>

    <xsl:template name="escape-xml">
        <xsl:param name="text"/>
        <xsl:if test="string-length($text) > 0">
            <xsl:variable name="char" select="substring($text, 1, 1)"/>
            <xsl:variable name="rest" select="substring($text, 2)"/>
            <xsl:choose>
                <xsl:when test="$char = '&amp;'"><xsl:text disable-output-escaping="yes">&amp;amp;</xsl:text></xsl:when>
                <xsl:when test="$char = '&lt;'"><xsl:text disable-output-escaping="yes">&amp;lt;</xsl:text></xsl:when>
                <xsl:when test="$char = '&gt;'"><xsl:text disable-output-escaping="yes">&amp;gt;</xsl:text></xsl:when>
                <xsl:when test="$char = '&quot;'"><xsl:text disable-output-escaping="yes">&amp;quot;</xsl:text></xsl:when>
                <xsl:when test="$char = &quot;&apos;&quot;"><xsl:text disable-output-escaping="yes">&amp;apos;</xsl:text></xsl:when>
                <xsl:otherwise><xsl:value-of select="$char"/></xsl:otherwise>
            </xsl:choose>
            <xsl:call-template name="escape-xml">
                <xsl:with-param name="text" select="$rest"/>
            </xsl:call-template>
        </xsl:if>
    </xsl:template>

    <xsl:template match="*">
        <xsl:call-template name="indent">
            <xsl:with-param name="depth" select="count(ancestor::*)"/>
        </xsl:call-template>
        <xsl:text disable-output-escaping="yes">&lt;</xsl:text>
        <xsl:value-of select="name()"/>
        <xsl:apply-templates select="@*"/>

        <xsl:choose>
            <xsl:when test="node()">
                <xsl:text disable-output-escaping="yes">></xsl:text>
                <xsl:text>&#xa;</xsl:text>
                <xsl:apply-templates select="node()"/>
                <xsl:call-template name="indent">
                    <xsl:with-param name="depth" select="count(ancestor::*)"/>
                </xsl:call-template>
                <xsl:text disable-output-escaping="yes">&lt;/</xsl:text>
                <xsl:value-of select="name()"/>
                <xsl:text disable-output-escaping="yes">></xsl:text>
                <xsl:text>&#xa;</xsl:text>
                <xsl:if test="name() = 'issue'">
                    <xsl:text>&#xa;</xsl:text>
                </xsl:if>
            </xsl:when>
            <xsl:otherwise>
                <xsl:text disable-output-escaping="yes">/></xsl:text>
                <xsl:text>&#xa;</xsl:text>
            </xsl:otherwise>
        </xsl:choose>
    </xsl:template>

    <xsl:template match="@*">
        <xsl:text>&#xa;</xsl:text>
        <xsl:call-template name="indent">
            <xsl:with-param name="depth" select="count(ancestor::*)"/>
        </xsl:call-template>
        <xsl:value-of select="name()"/>
        <xsl:text disable-output-escaping="yes">="</xsl:text>
        <xsl:call-template name="escape-xml">
            <xsl:with-param name="text" select="."/>
        </xsl:call-template>
        <xsl:text disable-output-escaping="yes">"</xsl:text>
    </xsl:template>

</xsl:stylesheet>
"#;

pub fn check_for_xsltproc() -> Result<(), Box<dyn std::error::Error>> {
    let xsltproc_check = std::process::Command::new("xsltproc").arg("--version").output();
    if xsltproc_check.is_err() || !xsltproc_check.unwrap().status.success() {
        println!("Error: `xsltproc` not found or not executable.");
        // Use a more specific error type if desired.
        return Err("xsltproc check failed".into());
    }
    Ok(())
}
