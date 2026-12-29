// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class NewTagGroup extends Thing {
    /** The name of one of the app's icons, such as `tag`, `shield`, `warning`, `lock`, `star`, `flag`, `cloud`, `people` or `money`. */
    public String icon() {
        return read("icon", String.class);
    }

    public NewTagGroup icon(String value) {
        put("icon", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public NewTagGroup id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public NewTagGroup name(String value) {
        put("name", value);
        return this;
    }

    /** Where it is among the others. Without it it's the last. */
    public Double order() {
        return read("order", Double.class);
    }

    public NewTagGroup order(Double value) {
        put("order", value);
        return this;
    }
}
