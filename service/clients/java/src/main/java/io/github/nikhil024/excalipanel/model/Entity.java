// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** How much was done to one record in some days. What was done in proposals isn't in here until they're merged. */
public final class Entity extends Thing {
    /** By how many changes it was made or changed. For a diagram or a flow that's the number that the overview has. */
    public Long changes() {
        return read("changes", Long.class);
    }

    public Entity changes(Long value) {
        put("changes", value);
        return this;
    }

    /** By how many of these it was made, which can be more than one if it was brought back. */
    public Long created() {
        return read("created", Long.class);
    }

    public Entity created(Long value) {
        put("created", value);
        return this;
    }

    public Long deleted() {
        return read("deleted", Long.class);
    }

    public Entity deleted(Long value) {
        put("deleted", value);
        return this;
    }

    /** Whether it's still there. */
    public Boolean exists() {
        return read("exists", Boolean.class);
    }

    public Entity exists(Boolean value) {
        put("exists", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Entity id(String value) {
        put("id", value);
        return this;
    }

    public String kind() {
        return read("kind", String.class);
    }

    public Entity kind(String value) {
        put("kind", value);
        return this;
    }

    public String landscape() {
        return read("landscape", String.class);
    }

    public Entity landscape(String value) {
        put("landscape", value);
        return this;
    }

    /** When it was touched last. */
    public Long last() {
        return read("last", Long.class);
    }

    public Entity last(Long value) {
        put("last", value);
        return this;
    }

    /** What it's called now, or was last. */
    public String name() {
        return read("name", String.class);
    }

    public Entity name(String value) {
        put("name", value);
        return this;
    }

    /** What the landscape is called. */
    public String within() {
        return read("within", String.class);
    }

    public Entity within(String value) {
        put("within", value);
        return this;
    }
}
