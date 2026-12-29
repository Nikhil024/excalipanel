// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What flows.thumbnail can be asked with. */
public final class FlowsThumbnailQuery extends Thing {
    public Boolean dark() {
        return read("dark", Boolean.class);
    }

    public FlowsThumbnailQuery dark(Boolean value) {
        put("dark", value);
        return this;
    }

    public SmallFormat format() {
        return read("format", SmallFormat.class);
    }

    public FlowsThumbnailQuery format(SmallFormat value) {
        put("format", value);
        return this;
    }

    /** It fits into this as well. Without it it's as large as the width. */
    public Long height() {
        return read("height", Long.class);
    }

    public FlowsThumbnailQuery height(Long value) {
        put("height", value);
        return this;
    }

    /** In pixels, from 16 to 1024. Without it it's 320. */
    public Long width() {
        return read("width", Long.class);
    }

    public FlowsThumbnailQuery width(Long value) {
        put("width", value);
        return this;
    }

    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public FlowsThumbnailQuery draft(String value) {
        put("draft", value);
        return this;
    }

    /** A version, which can only be looked at. */
    public String version() {
        return read("version", String.class);
    }

    public FlowsThumbnailQuery version(String value) {
        put("version", value);
        return this;
    }
}
