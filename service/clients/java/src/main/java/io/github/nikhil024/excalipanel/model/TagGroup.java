// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class TagGroup extends Thing {
    /** The name of one of the app's icons. */
    public String icon() {
        return read("icon", String.class);
    }

    public TagGroup icon(String value) {
        put("icon", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public TagGroup id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public TagGroup name(String value) {
        put("name", value);
        return this;
    }

    public Double order() {
        return read("order", Double.class);
    }

    public TagGroup order(Double value) {
        put("order", value);
        return this;
    }
}
