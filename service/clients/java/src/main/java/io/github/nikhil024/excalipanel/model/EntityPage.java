// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A part of a list. With `next` as `cursor` there's more of it. */
public final class EntityPage extends Thing {
    public List<Entity> items() {
        return readList("items", Entity.class);
    }

    public EntityPage items(List<Entity> value) {
        put("items", value);
        return this;
    }

    /** Missing at the end. */
    public String next() {
        return read("next", String.class);
    }

    public EntityPage next(String value) {
        put("next", value);
        return this;
    }
}
