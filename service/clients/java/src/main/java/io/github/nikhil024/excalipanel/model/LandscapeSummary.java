// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A landscape, without what's in it. */
public final class LandscapeSummary extends Thing {
    public Long changed() {
        return read("changed", Long.class);
    }

    public LandscapeSummary changed(Long value) {
        put("changed", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public LandscapeSummary created(Long value) {
        put("created", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public LandscapeSummary id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public LandscapeSummary name(String value) {
        put("name", value);
        return this;
    }

    public String organization() {
        return read("organization", String.class);
    }

    public LandscapeSummary organization(String value) {
        put("organization", value);
        return this;
    }

    /** That of its last change. */
    public Long revision() {
        return read("revision", Long.class);
    }

    public LandscapeSummary revision(Long value) {
        put("revision", value);
        return this;
    }
}
