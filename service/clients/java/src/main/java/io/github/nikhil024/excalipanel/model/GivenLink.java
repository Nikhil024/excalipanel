// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A link, and its address if it was made just now. */
public final class GivenLink extends Thing {
    /** Told this once, and kept nowhere. Whoever has it sees what the link shows. */
    public String address() {
        return read("address", String.class);
    }

    public GivenLink address(String value) {
        put("address", value);
        return this;
    }

    /** The code for a page that has it in a frame. */
    public String embed() {
        return read("embed", String.class);
    }

    public GivenLink embed(String value) {
        put("embed", value);
        return this;
    }

    public LinkInfo link() {
        return read("link", LinkInfo.class);
    }

    public GivenLink link(LinkInfo value) {
        put("link", value);
        return this;
    }
}
