// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** How to draw a diagram. */
public final class NewPicture extends Thing {
    /** Whether there's a color behind it. There is if nothing is said. */
    public Boolean background() {
        return read("background", Boolean.class);
    }

    public NewPicture background(Boolean value) {
        put("background", value);
        return this;
    }

    /** A proposal, rather than how it is now. */
    public String draft() {
        return read("draft", String.class);
    }

    public NewPicture draft(String value) {
        put("draft", value);
        return this;
    }

    /** Whether the drawing is put into a PNG or SVG, so that Excalidraw can open it. */
    public Boolean editable() {
        return read("editable", Boolean.class);
    }

    public NewPicture editable(Boolean value) {
        put("editable", value);
        return this;
    }

    /** A flow on this diagram, whose steps get their numbers. What it isn't about is dimmed. */
    public String flow() {
        return read("flow", String.class);
    }

    public NewPicture flow(String value) {
        put("flow", value);
        return this;
    }

    /** Shows the flow as a diagram of its own, in place of on this one. */
    public FlowAs flowAs() {
        return read("flowAs", FlowAs.class);
    }

    public NewPicture flowAs(FlowAs value) {
        put("flowAs", value);
        return this;
    }

    /** All else is dimmed. If several kinds are said, it has to fit one of each. */
    public Facets focus() {
        return read("focus", Facets.class);
    }

    public NewPicture focus(Facets value) {
        put("focus", value);
        return this;
    }

    public Format format() {
        return read("format", Format.class);
    }

    public NewPicture format(Format value) {
        put("format", value);
        return this;
    }

    /** It's left out, with all that's in it. */
    public Facets hide() {
        return read("hide", Facets.class);
    }

    public NewPicture hide(Facets value) {
        put("hide", value);
        return this;
    }

    /** Whether there's a key for what's on it. A diagram that has one always takes it along. */
    public Boolean key() {
        return read("key", Boolean.class);
    }

    public NewPicture key(Boolean value) {
        put("key", value);
        return this;
    }

    /** For a PDF: how the page lies. */
    public Orientation orientation() {
        return read("orientation", Orientation.class);
    }

    public NewPicture orientation(Orientation value) {
        put("orientation", value);
        return this;
    }

    /** For a PDF: the size of the page. Without it it's as large as the diagram. */
    public PaperSize paper() {
        return read("paper", PaperSize.class);
    }

    public NewPicture paper(PaperSize value) {
        put("paper", value);
        return this;
    }

    /** Only the way through the flow over this path. */
    public String path() {
        return read("path", String.class);
    }

    public NewPicture path(String value) {
        put("path", value);
        return this;
    }

    /** How much larger than on the screen it is, from 0.1 to 10. It's 2 if nothing is said. */
    public Double scale() {
        return read("scale", Double.class);
    }

    public NewPicture scale(Double value) {
        put("scale", value);
        return this;
    }

    public Theme theme() {
        return read("theme", Theme.class);
    }

    public NewPicture theme(Theme value) {
        put("theme", value);
        return this;
    }

    /** A version, rather than how it is now. */
    public String version() {
        return read("version", String.class);
    }

    public NewPicture version(String value) {
        put("version", value);
        return this;
    }

    /** In pixels, up to 16,000. It's either this or `scale`. */
    public Double width() {
        return read("width", Double.class);
    }

    public NewPicture width(Double value) {
        put("width", value);
        return this;
    }
}
