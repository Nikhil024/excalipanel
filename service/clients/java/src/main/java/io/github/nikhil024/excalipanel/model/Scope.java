// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What an export is about. It never has more than that, apart from [`Exchange::references`]. */
public final class Scope extends Thing {
    public String kind() {
        return read("kind", String.class);
    }

    public Scope kind(String value) {
        put("kind", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Scope id(String value) {
        put("id", value);
        return this;
    }
}
