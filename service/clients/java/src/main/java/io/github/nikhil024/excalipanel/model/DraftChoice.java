// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What was decided about a conflict. */
public final class DraftChoice extends Thing {
    public String field() {
        return read("field", String.class);
    }

    public DraftChoice field(String value) {
        put("field", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public DraftChoice id(String value) {
        put("id", value);
        return this;
    }

    public String kind() {
        return read("kind", String.class);
    }

    public DraftChoice kind(String value) {
        put("kind", value);
        return this;
    }

    public DraftSide take() {
        return read("take", DraftSide.class);
    }

    public DraftChoice take(DraftSide value) {
        put("take", value);
        return this;
    }
}
