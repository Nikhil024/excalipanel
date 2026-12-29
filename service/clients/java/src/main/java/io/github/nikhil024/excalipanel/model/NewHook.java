// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What a webhook should be. */
public final class NewHook extends Thing {
    /** Such as `object` for all that happens to objects, or `object.deleted` for only that. */
    public List<String> events() {
        return readList("events", String.class);
    }

    public NewHook events(List<String> value) {
        put("events", value);
        return this;
    }

    /** The only landscapes that it's told of. Without it all of them, also those that come later. */
    public List<String> landscapes() {
        return readList("landscapes", String.class);
    }

    public NewHook landscapes(List<String> value) {
        put("landscapes", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public NewHook name(String value) {
        put("name", value);
        return this;
    }

    /** Where it's sent, beginning with `https://`. */
    public String url() {
        return read("url", String.class);
    }

    public NewHook url(String value) {
        put("url", value);
        return this;
    }
}
