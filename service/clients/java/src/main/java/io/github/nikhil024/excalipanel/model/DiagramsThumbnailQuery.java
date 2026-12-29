// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What diagrams.thumbnail can be asked with. */
public final class DiagramsThumbnailQuery extends Thing {
    public Boolean dark() {
        return read("dark", Boolean.class);
    }

    public DiagramsThumbnailQuery dark(Boolean value) {
        put("dark", value);
        return this;
    }

    public SmallFormat format() {
        return read("format", SmallFormat.class);
    }

    public DiagramsThumbnailQuery format(SmallFormat value) {
        put("format", value);
        return this;
    }

    /** It fits into this as well. Without it it's as large as the width. */
    public Long height() {
        return read("height", Long.class);
    }

    public DiagramsThumbnailQuery height(Long value) {
        put("height", value);
        return this;
    }

    /** In pixels, from 16 to 1024. Without it it's 320. */
    public Long width() {
        return read("width", Long.class);
    }

    public DiagramsThumbnailQuery width(Long value) {
        put("width", value);
        return this;
    }

    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public DiagramsThumbnailQuery draft(String value) {
        put("draft", value);
        return this;
    }

    /** A version, which can only be looked at. */
    public String version() {
        return read("version", String.class);
    }

    public DiagramsThumbnailQuery version(String value) {
        put("version", value);
        return this;
    }
}
