// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Where something answers. */
public final class Address extends Thing {
    public String description() {
        return read("description", String.class);
    }

    public Address description(String value) {
        put("description", value);
        return this;
    }

    public String url() {
        return read("url", String.class);
    }

    public Address url(String value) {
        put("url", value);
        return this;
    }
}
