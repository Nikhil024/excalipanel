// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What came of inviting each address. */
public final class AllInvited extends Thing {
    public List<Invited> items() {
        return readList("items", Invited.class);
    }

    public AllInvited items(List<Invited> value) {
        put("items", value);
        return this;
    }
}
