// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What delivery.get can be asked with. */
public final class DeliveryGetQuery extends Thing {
    /** The id of an environment. Without it the one that's called live or production, or else the first one. */
    public String environment() {
        return read("environment", String.class);
    }

    public DeliveryGetQuery environment(String value) {
        put("environment", value);
        return this;
    }

    /** Only what brought this object, what it's in, or something in it. */
    public String object() {
        return read("object", String.class);
    }

    public DeliveryGetQuery object(String value) {
        put("object", value);
        return this;
    }

    /** Only what brought something that this team owns. */
    public String team() {
        return read("team", String.class);
    }

    public DeliveryGetQuery team(String value) {
        put("team", value);
        return this;
    }

    /** How long back it goes: 4, 13, 26 or 52. Without it 13. */
    public Long weeks() {
        return read("weeks", Long.class);
    }

    public DeliveryGetQuery weeks(Long value) {
        put("weeks", value);
        return this;
    }
}
