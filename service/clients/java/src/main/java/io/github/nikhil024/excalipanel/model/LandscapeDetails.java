// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A landscape with what's written about it. */
public final class LandscapeDetails extends Thing {
    public Long changed() {
        return read("changed", Long.class);
    }

    public LandscapeDetails changed(Long value) {
        put("changed", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public LandscapeDetails created(Long value) {
        put("created", value);
        return this;
    }

    /** The domain that's shown first. */
    public String defaultDomain() {
        return read("defaultDomain", String.class);
    }

    public LandscapeDetails defaultDomain(String value) {
        put("defaultDomain", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public LandscapeDetails description(String value) {
        put("description", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public LandscapeDetails id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public LandscapeDetails name(String value) {
        put("name", value);
        return this;
    }

    public String organization() {
        return read("organization", String.class);
    }

    public LandscapeDetails organization(String value) {
        put("organization", value);
        return this;
    }

    /** That of its last change. */
    public Long revision() {
        return read("revision", Long.class);
    }

    public LandscapeDetails revision(Long value) {
        put("revision", value);
        return this;
    }
}
