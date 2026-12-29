// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class NewComment extends Thing {
    public Place anchor() {
        return read("anchor", Place.class);
    }

    public NewComment anchor(Place value) {
        put("anchor", value);
        return this;
    }

    public Category category() {
        return read("category", Category.class);
    }

    public NewComment category(Category value) {
        put("category", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public NewComment id(String value) {
        put("id", value);
        return this;
    }

    /** `<@id>` mentions somebody who may look at the landscape. */
    public String text() {
        return read("text", String.class);
    }

    public NewComment text(String value) {
        put("text", value);
        return this;
    }
}
