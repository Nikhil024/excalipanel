// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What to export, and as what. Of these, only one can be said: `domain`, `object`, `diagram` or `flow`. Without any it's all of it. */
public final class NewExport extends Thing {
    /** What's shown on a diagram. */
    public String diagram() {
        return read("diagram", String.class);
    }

    public NewExport diagram(String value) {
        put("diagram", value);
        return this;
    }

    /** A domain with all that's in it. */
    public String domain() {
        return read("domain", String.class);
    }

    public NewExport domain(String value) {
        put("domain", value);
        return this;
    }

    /** A proposal, rather than how it is now. */
    public String draft() {
        return read("draft", String.class);
    }

    public NewExport draft(String value) {
        put("draft", value);
        return this;
    }

    /** Whether a report also has what was found in how things are put together. Only for `pdf`, `html`, `markdown` and `llms`. */
    public Boolean findings() {
        return read("findings", Boolean.class);
    }

    public NewExport findings(Boolean value) {
        put("findings", value);
        return this;
    }

    /** What the steps of a flow are about. */
    public String flow() {
        return read("flow", String.class);
    }

    public NewExport flow(String value) {
        put("flow", value);
        return this;
    }

    public ExportFormat format() {
        return read("format", ExportFormat.class);
    }

    public NewExport format(ExportFormat value) {
        put("format", value);
        return this;
    }

    /** Whether everything has its id beside its name. Only for `by-hand`. */
    public Boolean ids() {
        return read("ids", Boolean.class);
    }

    public NewExport ids(Boolean value) {
        put("ids", value);
        return this;
    }

    /** An object with all that's in it. */
    public String object() {
        return read("object", String.class);
    }

    public NewExport object(String value) {
        put("object", value);
        return this;
    }

    /** How the pages of a PDF lie. */
    public Orientation orientation() {
        return read("orientation", Orientation.class);
    }

    public NewExport orientation(Orientation value) {
        put("orientation", value);
        return this;
    }

    /** The size of the pages of a PDF, A4 if nothing is said. */
    public PaperSize paper() {
        return read("paper", PaperSize.class);
    }

    public NewExport paper(PaperSize value) {
        put("paper", value);
        return this;
    }

    /** Whether paths, mail addresses and links with keys are left out. They are if nothing is said. */
    public Boolean redact() {
        return read("redact", Boolean.class);
    }

    public NewExport redact(Boolean value) {
        put("redact", value);
        return this;
    }

    /** The newest version of the schema that you can read, for `json` and `yaml`. It's 1, 2 or 3. A file is always written as the oldest one that has all that's in it. If it needs more than you can read, the export fails and says so. */
    public Long schemaVersion() {
        return read("schemaVersion", Long.class);
    }

    public NewExport schemaVersion(Long value) {
        put("schemaVersion", value);
        return this;
    }

    /** A version, rather than how it is now. */
    public String version() {
        return read("version", String.class);
    }

    public NewExport version(String value) {
        put("version", value);
        return this;
    }
}
