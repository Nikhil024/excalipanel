// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Whether others are to look at a proposal, and who's asked to. */
public final class ReviewFields extends Thing {
    /** People to ask who aren't asked yet, by their ids from `/readers`. */
    public List<String> ask() {
        return readList("ask", String.class);
    }

    public ReviewFields ask(List<String> value) {
        put("ask", value);
        return this;
    }

    /** `false` says that it's being worked on again. */
    public Boolean ready() {
        return read("ready", Boolean.class);
    }

    public ReviewFields ready(Boolean value) {
        put("ready", value);
        return this;
    }
}
