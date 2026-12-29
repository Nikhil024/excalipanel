// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A landscape with something that a team owns. */
public final class OwnedLandscape extends Thing {
    public String id() {
        return read("id", String.class);
    }

    public OwnedLandscape id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public OwnedLandscape name(String value) {
        put("name", value);
        return this;
    }

    /** How many objects there it owns. */
    public Long objects() {
        return read("objects", Long.class);
    }

    public OwnedLandscape objects(Long value) {
        put("objects", value);
        return this;
    }
}
