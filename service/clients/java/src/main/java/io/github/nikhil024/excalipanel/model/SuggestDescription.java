// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class SuggestDescription extends Thing {
    /** Only tells what would be sent, and sends nothing. */
    public Boolean preview() {
        return read("preview", Boolean.class);
    }

    public SuggestDescription preview(Boolean value) {
        put("preview", value);
        return this;
    }

    /** Domains of which nothing is sent. */
    public List<String> withoutDomains() {
        return readList("withoutDomains", String.class);
    }

    public SuggestDescription withoutDomains(List<String> value) {
        put("withoutDomains", value);
        return this;
    }
}
