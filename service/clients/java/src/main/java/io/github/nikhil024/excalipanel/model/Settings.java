// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What an organization has decided for itself. What's missing is as it is by default. */
public final class Settings extends Thing {
    /** Whether AI may be used on landscapes of the organization. */
    public Boolean ai() {
        return read("ai", Boolean.class);
    }

    public Settings ai(Boolean value) {
        put("ai", value);
        return this;
    }

    /** Only these models of AI, if there are any in here. */
    public List<String> aiModels() {
        return readList("aiModels", String.class);
    }

    public Settings aiModels(List<String> value) {
        put("aiModels", value);
        return this;
    }

    /** What assistants may do in the name of whoever lets them in: `off`, `read` or `write`. */
    public String assistants() {
        return read("assistants", String.class);
    }

    public Settings assistants(String value) {
        put("assistants", value);
        return this;
    }

    /** For how many days it's kept who did what. */
    public Long auditDays() {
        return read("auditDays", Long.class);
    }

    public Settings auditDays(Long value) {
        put("auditDays", value);
        return this;
    }

    /** Whether editors may invite people. Admins always do. */
    public Boolean editorsInvite() {
        return read("editorsInvite", Boolean.class);
    }

    public Settings editorsInvite(Boolean value) {
        put("editorsInvite", value);
        return this;
    }

    public Boolean editorsShare() {
        return read("editorsShare", Boolean.class);
    }

    public Settings editorsShare(Boolean value) {
        put("editorsShare", value);
        return this;
    }

    /** People with an address at one of these may use links then, besides those at the domains of the organization. */
    public List<String> guestDomains() {
        return readList("guestDomains", String.class);
    }

    public Settings guestDomains(List<String> value) {
        put("guestDomains", value);
        return this;
    }

    /** Whether apps get at it with keys of their own. */
    public Boolean integrations() {
        return read("integrations", Boolean.class);
    }

    public Settings integrations(Boolean value) {
        put("integrations", value);
        return this;
    }

    /** How new lines are drawn: `curved`, `straight` or `orthogonal`. */
    public String line() {
        return read("line", String.class);
    }

    public Settings line(String value) {
        put("line", value);
        return this;
    }

    /** Whether there can be links to landscapes at all, and whether editors make them. */
    public Boolean links() {
        return read("links", Boolean.class);
    }

    public Settings links(Boolean value) {
        put("links", value);
        return this;
    }

    /** Whether whoever has a link also has to say who they are, by the single sign-on of the organization. */
    public Boolean linksSso() {
        return read("linksSso", Boolean.class);
    }

    public Settings linksSso(Boolean value) {
        put("linksSso", value);
        return this;
    }

    /** Whether people who want to can look back at a year. */
    public Boolean recap() {
        return read("recap", Boolean.class);
    }

    public Settings recap(Boolean value) {
        put("recap", value);
        return this;
    }
}
