// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What a copy would be. */
public final class CopyPreview extends Thing {
    /** How many of each kind there would be in it. */
    public Map<String, Long> has() {
        return readMap("has", Long.class);
    }

    public CopyPreview has(Map<String, Long> value) {
        put("has", value);
        return this;
    }

    /** What would stay behind, and how much of it. */
    public Map<String, Long> leftOut() {
        return readMap("leftOut", Long.class);
    }

    public CopyPreview leftOut(Map<String, Long> value) {
        put("leftOut", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public CopyPreview name(String value) {
        put("name", value);
        return this;
    }

    /** What the other organization is called. */
    public String organization() {
        return read("organization", String.class);
    }

    public CopyPreview organization(String value) {
        put("organization", value);
        return this;
    }

    /** Send it as `Expected-Revision` to copy exactly this. */
    public Long revision() {
        return read("revision", Long.class);
    }

    public CopyPreview revision(Long value) {
        put("revision", value);
        return this;
    }

    /** How many people of the other organization would see it at once. */
    public Long seenBy() {
        return read("seenBy", Long.class);
    }

    public CopyPreview seenBy(Long value) {
        put("seenBy", value);
        return this;
    }
}
