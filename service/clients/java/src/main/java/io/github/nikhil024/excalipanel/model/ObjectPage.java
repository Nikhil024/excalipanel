// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A part of a list. With `next` as `cursor` there's more of it. */
public final class ObjectPage extends Thing {
    public List<ModelObject> items() {
        return readList("items", ModelObject.class);
    }

    public ObjectPage items(List<ModelObject> value) {
        put("items", value);
        return this;
    }

    /** Missing at the end. */
    public String next() {
        return read("next", String.class);
    }

    public ObjectPage next(String value) {
        put("next", value);
        return this;
    }
}
